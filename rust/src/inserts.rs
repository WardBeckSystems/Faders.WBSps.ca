// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The inserts of the strips and the sub-groups: the sends, and the wiring to the FILTERS and COMPRESSOR racks over
//! their own API.
//!
//! Why a separate file: the wiring of the inserts is one job. A plugin talks to another plugin only through the host
//! (POST /api/racks), never through its crate. lib.rs calls `link` from POST and `start`; worker.rs reads the returns.

use crate::{group_ins_ret_flow, group_ins_send_flow, group_insert_module, group_send_flow, ins_ret_flow, ins_send_flow, insert_module, rack, rack_out, send_flow, stereo, Rack, INSERT_NAME, RATE, STRIPS};
use serde_json::{json, Value};
use std::sync::Arc;
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::{lock, RING_S};

/// Sends a POST to /api/racks through the host, and logs an error.
///
/// Why: the inserts point the rack modules at their sends. A plugin talks to another plugin only through the host.
fn rack_post(v: Value) {
    match wbs_plugin::route_post("/api/racks", &v.to_string()) {
        Some(Ok(_)) => {}
        Some(Err(e)) => wbs_log::warn("faders", &format!("racks: {e}")),
        None => wbs_log::warn("faders", "racks: no /api/racks in this TAP"),
    }
}

/// Gives the source of a rack module now (None: the module does not run).
///
/// Why: when an insert goes out, the rack clears the source of the module only if it is still the send of the rack.
fn rack_source(id: &str) -> Option<String> {
    let Some(Ok(wbs_plugin::reply::Reply::Json(_, body))) = wbs_plugin::route_get("/api/racks", "") else { return None };
    let v: Value = serde_json::from_slice(&body).ok()?;
    v.pointer(&format!("/racks/{}/source", id.replace('~', "~0").replace('/', "~1"))).and_then(Value::as_str).map(str::to_string)
}

/// The owner of an insert: strip k or sub-group g (both 0-based).
///
/// Why: the strips and the sub-groups have the same three inserts, with different names and modules.
#[derive(Clone, Copy)]
pub(crate) enum Slot {
    Strip(usize),
    Group(usize),
}

impl Slot {
    /// Gives the rack module of insert `w` (0 EQ, 1 COMPRESSOR).
    pub(crate) fn module(self, w: usize) -> String {
        match self {
            Slot::Strip(k) => insert_module(k, w),
            Slot::Group(g) => group_insert_module(g, w),
        }
    }
    /// Gives the send flow of insert `w` (2: the INSERT point).
    pub(crate) fn send(self, w: usize) -> String {
        match (self, w) {
            (Slot::Strip(k), 2) => ins_send_flow(k),
            (Slot::Group(g), 2) => group_ins_send_flow(g),
            (Slot::Strip(k), _) => send_flow(k, w),
            (Slot::Group(g), _) => group_send_flow(g, w),
        }
    }
    /// Gives the return flow of insert `w`: the output of the rack module, or the ROUTER return of the INSERT point.
    pub(crate) fn ret(self, w: usize) -> String {
        match (self, w) {
            (Slot::Strip(k), 2) => ins_ret_flow(k),
            (Slot::Group(g), 2) => group_ins_ret_flow(g),
            _ => rack_out(&self.module(w)),
        }
    }
    /// Tells if insert `w` is switched in now.
    fn on(self, r: &Rack, w: usize) -> bool {
        match self {
            Slot::Strip(k) => if w < 2 { r.strips[k].ins[w] } else { r.strips[k].point },
            Slot::Group(g) => if w < 2 { r.groups[g].ins[w] } else { r.groups[g].point },
        }
    }
    /// Tells if insert `w` is wired now: switched in, and (for a channel) a flow is assigned. A channel without a flow
    /// keeps its switches, but has no send, no module and no return (user, 2026-12-12: "it should grow ONLY if there
    /// is something assigned").
    pub(crate) fn wired(self, r: &Rack, w: usize) -> bool {
        self.on(r, w) && match self {
            Slot::Strip(k) => !r.strips[k].flow.is_empty(),
            Slot::Group(_) => true,
        }
    }
    /// Gives the index in Rack::sends (and in the returns of the worker, / W).
    fn index(self) -> usize {
        match self {
            Slot::Strip(k) => k,
            Slot::Group(g) => STRIPS + g,
        }
    }
    /// Gives the owner of index `i` (the reverse of `index`).
    pub(crate) fn of(i: usize) -> Slot {
        if i < STRIPS { Slot::Strip(i) } else { Slot::Group(i - STRIPS) }
    }
    /// Gives the name for the logs and errors: "CH n" or "SUB-GROUP n".
    pub(crate) fn name(self) -> String {
        match self {
            Slot::Strip(k) => format!("CH {}", k + 1),
            Slot::Group(g) => format!("SUB-GROUP {}", g + 1),
        }
    }
    /// Gives the width of the send: the width of the strip, or 2 for the folded stereo of a sub-group.
    pub(crate) fn channels(self) -> usize {
        match self {
            Slot::Strip(k) => if stereo(k) { 2 } else { 1 },
            Slot::Group(_) => 2,
        }
    }
    /// Gives the label of the send of insert `w`, for example "M470F CH 3 EQ SEND".
    pub(crate) fn label(self, w: usize) -> String {
        match self {
            Slot::Strip(k) => format!("M470F {} {} {} SEND", if stereo(k) { "ST" } else { "CH" }, k + 1, INSERT_NAME[w]),
            Slot::Group(g) => format!("M473 SUB-GROUP {} {} SEND", g + 1, INSERT_NAME[w]),
        }
    }
}

/// Makes the send flow of insert `w` of `at` once, and gives it.
///
/// Why: the module or the ROUTER needs the send before the worker writes it.
fn ensure_send(r: &mut Rack, at: Slot, w: usize) -> Arc<MxlFlow> {
    if let Some(f) = &r.sends[at.index()][w] {
        return f.clone();
    }
    let (id, ch, label) = (at.send(w), at.channels(), at.label(w));
    let e = engine();
    let f = Arc::new(MxlFlow::new(&e.shm_base_dir(), &e.domain_id(), &id, &label, RATE, ch, RATE as usize * RING_S, 256, "rack"));
    wbs_mxl::register_flow(f.clone());
    wbs_log::info("faders", &format!("writing {id} ({ch} ch) to {}", if w == 2 { "the ROUTER".to_string() } else { at.module(w) }));
    r.sends[at.index()][w] = Some(f.clone());
    f
}

/// Wires insert `w` of a strip or a sub-group in or out.
///
/// - In: the rack makes the send and points the module at it.
/// - Out: the rack clears the source of the module (only if it is still the send of the rack) and closes the send.
/// - The INSERT point (w 2) has no module: the rack only makes or closes its send. The ROUTER does the rest.
///
/// Why: POST and `start` call it when an insert changes.
pub(crate) fn link(at: Slot, w: usize, on: bool) {
    let id = if w == 2 { String::new() } else { at.module(w) };
    let send = at.send(w);
    if w == 2 && on {
        ensure_send(&mut lock(rack()), at, w);
        wbs_log::info("faders", &format!("{} INSERT in: {send} → the ROUTER, back from {}", at.name(), at.ret(w)));
    } else if on {
        ensure_send(&mut lock(rack()), at, w);
        rack_post(json!({"id": id, "source": send}));
        wbs_log::info("faders", &format!("{} {} in: {id}", at.name(), INSERT_NAME[w]));
    } else {
        if w < 2 && rack_source(&id).as_deref() == Some(send.as_str()) {
            rack_post(json!({"id": id, "source": ""}));
        }
        if let Some(f) = lock(rack()).sends[at.index()][w].take() {
            wbs_mxl::unregister_flow(&f.flow_id);
            f.close();
        }
        wbs_log::info("faders", &format!("{} {} out", at.name(), INSERT_NAME[w]));
    }
}

/// Sets the label of the signal that comes back into the INSERT point of `at` ("" while none comes).
///
/// Why: GET shows it, and the signal path uses the return only while a signal comes back.
pub(crate) fn set_ins_label(at: Slot, l: String) {
    let mut r = lock(rack());
    match at {
        Slot::Strip(k) => r.strips[k].ins_label = l,
        Slot::Group(g) => r.groups[g].ins_label = l,
    }
}
