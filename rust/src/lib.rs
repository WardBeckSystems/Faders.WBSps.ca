// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The FADERS rack (the M470F modules of the XTM): the faders of the console, with the Penny & Giles fader of the
//! AMS-81, the four AUX sends of the M470A and the assigns of the M470C (MASTER 1 / 2, SUB 1 … 8), onto the buses
//! of the console.
//!
//! Why: the console needs channels that mix the MXL flows onto buses, with the controls of the Ward-Beck modules.
//!
//! This file holds the state of the rack, its API and its start. Other files:
//! - names.rs: the names of the insert modules and of the send and return flows.
//! - mix.rs: the gain laws, the fold to stereo and the sum onto the buses.
//! - inserts.rs: the wiring of the inserts to the FILTERS and COMPRESSOR racks and to the ROUTER.
//! - worker.rs: the thread that reads the inputs, mixes them and writes the buses.
//! - store.rs: the settings in faders.json.
//! - plugin.rs: the plugin that connects the crate to the Tap host (the route, the signal path, the parameters).
//! - types.rs: the typed GET /api/faders reply. Its JSON Schema is schema/faders.schema.json; the XTM makes the
//!   TypeScript types of the face from it (XTM.WBSps.ca#22).
//!
//! ## The channels
//!
//! Channels 1 … 128 are mono: the first channel of an MXL flow (user, 2026-12-09: "so i think we need to make 16 mono
//! channels and routers"; before: 1-8 mono + ST 9-12). Channel n is position n of the placement in the XTM.
//! Channels 25 … 128 are not placed (user, 2026-12-12: "channel 25-48 … not placed. just wild user specific usages"; 49-128 since 2026-12-13).
//! A channel costs nothing until a flow is assigned to it ("it should grow ONLY if there is something assigned"): the
//! rack wires its inserts, makes their sends and runs its DSP only while it has a flow.
//!
//! Each strip has these controls:
//! - The fader: −80 dB (OFF) … +15 dB (`FADER_RANGE`); 0 dB (unity) is at the −15 mark of its scale.
//! - PAN: constant power, −3 dB at the centre. On a stereo strip, PAN is the balance.
//! - CH ON.
//! - The assigns M1 (left) and M2 (right).
//! - SUB 1 … 8, in pairs 1/2 … 7/8: odd = the left share, even = the right share, after the fader.
//! - AUX 1 … 8: the strip summed to mono (stereo: (L+R)/2) × the send level (−60 = OFF … +10 dB), with its ON key
//!   (as on the M520; off = silent). PRE is before the fader, but still × CH ON. Else the send is after the fader.
//!
//! ## The inserts
//!
//! Before the fader, in this order: SENSITIVITY (the input trim, −20 … +20 dB), the EQ insert and the COMPRESSOR
//! insert. Each insert has its own switch (`filt`, `comp`) and is wired over MXL to the FILTERS and COMPRESSOR racks:
//! - EQ: CH 1 … 8 → M462B.11 … M462B.18, CH 9 … 16 → M462A.11 … M462A.18, CH 17 … 24 → M462.11 … M462.18. CH 25 … 48
//!   use the same models at copies .51 … .58. (.31 … .38 are the sub-groups', .41 … .48 are the INTERCOM's.) Each
//!   rack has a bank of eight: copy 11 / 51 + the place of the strip in its bank.
//! - COMPRESSOR: CH 1 … 24 → M466, M466.2 … M466.24. CH 25 … 48 → M466.51 … M466.74.
//! - CH 49 … 128: copy 100 + n of both (M462B.149 …, M466.149 … M466.228), the EQ model going round by bank.
//!
//! When an insert is in, the rack sends the signal as its own flow (wbs-faders-filt-<n>, wbs-faders-comp-<n>; the
//! width of the channel). It sets the source of the module to that flow (POST /api/racks), and takes the channel back
//! from the output of the module (wbs-rack-<id>). When the insert goes out, the rack clears the source of the module
//! only if it is still the send of the rack. A module whose output does not run passes the dry signal. Thus a channel
//! never goes silent.
//!
//! The EQ is in from the start (a new strip, or an older file without `filt`). The rack wires it at the start, so
//! that it is in the path between the router and the fader (user, 2026-12-10). The IN key of the module is its
//! bypass. The COMPRESSOR is out at the start (M466 … M466.4 are also in the COMPRESSOR rack).
//!
//! Then the INSERT point (user, 2026-12-10: "each M470A needs this patchable thing as well"), still before the fader:
//! EQ → COMPRESSOR → INSERT → fader. When it is in (`ins`), the signal goes out on wbs-faders-ins-<n> (the width of
//! the strip; "M470F CH n INSERT SEND"). It comes back from the insert return of the channel in the ROUTER,
//! wbs-router-ins-ch-<n> (INS CH n, a destination in the INPUTS router: "if it's routed there to that input in the
//! input section, this is the way"; its first channel). When nothing is routed there, there is no return flow: only
//! the send, and the signal stays dry. When it is out, there is no send.
//!
//! SOLO (of the M470A) is solo in place. While a strip is soloed, MASTER and SUB carry only the soloed strips. The AUX
//! sends do not change (PRE and POST as before).
//!
//! ## The outputs
//!
//! Three transmitters: wbs-faders-master (2 ch, "FADERS MASTER"), wbs-faders-sub (8 ch, "FADERS SUB 1-8"),
//! wbs-faders-aux (8 ch, "FADERS AUX 1-8"). Each gain moves on a 10 ms ramp, so that a fader move never clicks.
//!
//! Each SUB and each AUX also has its own summing output. The rack makes it while a signal is routed to it (user,
//! 2026-12-06: "these all need to go to a summing out", "all the S1- and Auxes should be created dynamically"):
//! - wbs-faders-s<n> ("FADERS SUB n", 1 ch) while the SUB n key of a strip is in.
//! - wbs-faders-a<n> ("FADERS AUX n") while a strip sends to AUX n (its ON in, its level above off).
//!
//! The rack closes the output when the last one lets go. GET lists them in `outs`.
//!
//! ## The sub-groups
//!
//! The SUB-GROUPS (M473, the SUMMING tab; user, 2026-12-09: "this is a sub group module summing point", "busses can
//! be however big into a sub group", "it can route to the masters and auxes") are eight summing points:
//! - M473 n takes SUB n of the console directly, in the mix of the rack (user, 2026-12-09: "the M473 should be getting
//!   their inputs from the console busses", "as direct as possible": never out to a flow and back).
//! - A flow of any width can be added beside it (the 2.0 / 4.0 / 5.1 mix of the placement, a PRE-MIX bus …; never an
//!   output of the rack).
//! - LEVEL (the range of the fader) and ON.
//! - M1 / M2 onto the masters (folded to stereo: mono to both, 4.0 and 5.1 by the ITU fold, more by odd / even).
//! - AUX 1 … 8 (its mono sum, PRE / POST, ON), as on a strip.
//!
//! Each sub-group has the two inserts of a strip, EQ then COMPRESSOR (`filt`, `comp`), on its folded stereo, before
//! its LEVEL / ON go onto the masters and the auxes: SUB-GROUP 1 … 8 → EQ M462B.31 … M462B.38, COMPRESSOR
//! M466.31 … M466.38. The sends are 2-channel flows wbs-faders-gfilt-<n>, wbs-faders-gcomp-<n> ("M473 SUB-GROUP n EQ
//! SEND"), wired and dry as on a strip. Both are in from the start (their modules are the groups' own), and the rack
//! wires them at the start.
//!
//! Then the INSERT point of the group (user, 2026-12-10: "the sub groups need an insert point", "and that should be
//! compression pre fader"), as on a strip: EQ → COMPRESSOR → INSERT → level. The send is wbs-faders-gins-<n> (2 ch,
//! "M473 SUB-GROUP n INSERT SEND"). The return is INS SG n of the ROUTER, wbs-router-ins-sg-<n> (1 ch goes to both
//! sides; with more, the first two).
//!
//! The AUX MASTERS (M479; user, 2026-12-09: "aux 1234 need an M479 aux summing module"): AUX 1 … 8 each have a LEVEL
//! (−60 off … +10 dB) and ON, after the sum, before the transmitters (wbs-faders-aux, wbs-faders-a<n>).
//!
//! The INTERCOM talks into AUX n through its matrix (COMS wbs-coms-aux<n>). The rack adds it before the M479 of the AUX.
//!
//! ## API
//!
//! - GET  /api/faders: {channels: [{ch, stereo, flow, label, sens_db, filt, comp, filt_module, comp_module, ins,
//!   ins_send, ins_ret, ins_label (the label of the return, "" while nothing comes back), level_db, pan, on, solo, m1,
//!   m2, subs: [8], aux: [{level_db, pre, on}] ×4, dbfs}] ×128, groups, aux_masters, buses: {master|sub|aux: {flow,
//!   dbfs}}, outs: [{flow, label, bus: "sub"|"aux", n}] (the summing outputs now), error}
//! - … groups: [{group, flow, label, channels, filt, comp, filt_module, comp_module, ins, ins_send, ins_ret,
//!   ins_label, level_db, on, m1, m2, aux: [{level_db, pre, on}] ×4, dbfs: [channels]}] ×8
//! - … aux_masters: [{level_db, on, talk (the INTERCOM talk wbs-coms-aux<n> is read)}] ×4
//! - POST /api/faders: {ch: 1…128, flow?, sens_db?, filt?, comp?, ins?, level_db?, pan?, push?, pull?, on?, solo?, m1?,
//!   m2?, subs?: [bool ×8] | {"n": bool}}
//! - POST /api/faders: {ch: 1…128, aux: 1…4, level_db?, pre?, on?}
//! - POST /api/faders: {group: 1…8, flow?, filt?, comp?, ins?, level_db?, on?, m1?, m2?}
//! - POST /api/faders: {group: 1…8, aux: 1…4, level_db?, pre?, on?}
//! - POST /api/faders: {aux_master: 1…4, level_db?, on?}
//! - POST /api/faders: {gca: 1…8, level_db?, on?} (a GCA master, M470G); {ch, gca: 0…8} puts a strip on a GCA
//! - … gcas: [{gca, level_db, on, strips: [ch]}] ×8; each channel has gca: 0 (none) … 8
//!
//! `ins_ret` is fixed. The ROUTER patches it: POST /api/router {ins_ch | ins_sg: n, inputs: [flow]}.
//!
//! The Tap keeps the settings in faders.json beside the log.

mod inserts;
mod mix;
mod names;
mod plugin;
mod store;
pub mod types;
mod worker;
#[cfg(test)]
mod api_tests;
pub mod body;
pub use mix::{apply, aux_gain, fader_gain, fold, pan_law, send_live, sens_gain};
pub use names::{after_inserts, group_ins_ret_flow, group_ins_send_flow, group_insert_module, group_send_flow, ins_ret_flow, ins_send_flow, insert_feed, insert_module, rack_out, send_flow};
pub use plugin::plug;

use body::{ChSet, FadersPost, GroupSet};
use inserts::{link, Slot};
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use store::{restore, save};
use wbs_mxl::MxlFlow;
use wbs_rackio::lock;
use worker::worker;

/// The number of channels of the console: 1 … 24 are the placement's, 25 … 128 are the user's own (not placed). 128 =
/// 16 banks of eight (user, 2026-12-13: "Make the console 128 channels wide").
///
/// Why: the API, the parameters, the devices and the face count to this number. A strip without a flow costs no
/// DSP, no reader, no send and no insert module (the worker skips it; `Slot::wired`): only its settings (~0.3 KB).
pub const STRIPS: usize = 128;
/// The console's width before 2026-12-13 (48). Why: CH 49 on take insert module copies 100 + n (names.rs).
pub const WIDE: usize = 48;
/// The number of channels that a placement fills. Why: the inserts of 25 … 128 use other module copies.
pub const PLACED: usize = 24;
/// Tells if strip `k` is stereo. Each channel is mono now (the stereo ST 9 … 12 were removed on 2026-12-09).
///
/// Why: the function stays, so that a stereo strip can come back without a change in each caller.
pub fn stereo(_k: usize) -> bool {
    false
}
/// The fader range as gain, dB: off at the bottom, +15 at the top. The scale on the face is 0 at the top and its −15
/// mark is unity (0 dB of gain), where a fader starts (user, 2026-12-16: "across all things 0 is the top and -15 is unity and
/// the starting point").
/// So a level saved before the change keeps its gain. Why: POST, the save, the parameters and `fader_gain` use it.
pub const FADER_RANGE: [f64; 2] = [-80.0, 15.0];
/// The range of an AUX send and an AUX master, dB (the bottom is off). Why: POST, the save and `aux_gain` use it.
pub const AUX_RANGE: [f64; 2] = [-60.0, 10.0];
/// The AUX buses: eight (user, 2026-12-17: "we need to now make 8 auxiliaries"), each with its M479 master.
pub const AUXES: usize = 8;
/// The SENSITIVITY range, dB. Why: POST, the save and `sens_gain` clamp the trim to it.
pub const SENS_RANGE: [f64; 2] = [-20.0, 20.0];
/// The keys of the two inserts, in the order of the signal. Why: the API, the send names and the signal path use them.
pub const INSERTS: [&str; 2] = ["filt", "comp"];
/// The names of the inserts, then of the INSERT point (slot 2 of the sends and the returns). Why: labels and logs.
const INSERT_NAME: [&str; 3] = ["EQ", "COMPRESSOR", "INSERT"];
/// The number of sends and returns of each strip and each group: EQ, COMPRESSOR, the INSERT point.
const W: usize = 3;

/// The sample rate of the rack, Hz.
const RATE: u32 = 48000;
/// The time constant of the gain ramps, in seconds. Why: a fader move must not click.
const RAMP_S: f64 = 0.01;
/// The three transmitters: flow id, label, channels. Why: the worker writes them, and GET and the devices list them.
pub const OUTS: [(&str, &str, usize); 3] =
    [("wbs-faders-master", "FADERS MASTER", 2), ("wbs-faders-sub", "FADERS SUB 1-8", 8), ("wbs-faders-aux", "FADERS AUX 1-8", AUXES)];
/// The number of SUB buses (SUB 1 … 8).
pub const SUBS: usize = 8;
/// The number of GCA masters (M470G; user, 2026-12-13: "there should be 8 GCA to start").
pub const GCAS: usize = 8;
/// The number of summing outputs that the rack makes on demand: SUB 1 … 8, then AUX 1 … 8.
const DYN: usize = SUBS + AUXES;
/// Gives the flow id and the label of summing output `j`. Why: the worker makes it, and GET and the devices list it.
fn dyn_out(j: usize) -> (String, String) {
    if j < SUBS { (format!("wbs-faders-s{}", j + 1), format!("FADERS SUB {}", j + 1)) } else { (format!("wbs-faders-a{}", j - SUBS + 1), format!("FADERS AUX {}", j - SUBS + 1)) }
}
/// Tells which summing outputs have a signal routed to them now.
///
/// Why: the user asked for outputs that the rack makes only on demand (user, 2026-12-06: "all the S1- and Auxes should
/// be created dynamically").
fn dyn_wanted(strips: &[Strip], groups: &[Group]) -> [bool; DYN] {
    let mut w = [false; DYN];
    for g in groups {
        for (a, x) in g.aux.iter().enumerate() {
            w[SUBS + a] |= x.live();
        }
    }
    for s in strips {
        for (k, on) in s.subs.iter().enumerate() {
            w[k] |= *on;
        }
        for (a, x) in s.aux.iter().enumerate() {
            w[SUBS + a] |= x.live();
        }
    }
    w
}
/// The number of coefficients of a strip: master L, R, sub 1 … 8, aux 1 … 8.
const NC: usize = 2 + SUBS + AUXES;
/// The index of the coefficient of AUX 1.
const AUX0: usize = 2 + SUBS;

/// One AUX send of a strip or a sub-group: its level, PRE (before the fader) and ON.
#[derive(Clone, Copy)]
pub struct Aux {
    /// The send level, dB (`AUX_RANGE`; the bottom is off).
    pub level_db: f64,
    /// PRE: the send is before the fader.
    pub pre: bool,
    /// The ON key of the send.
    pub on: bool,
}

impl Aux {
    /// Tells if the send reaches its AUX bus (`send_live`). Why: the mix and the summing outputs ask it.
    pub fn live(&self) -> bool {
        send_live(self.on, self.level_db)
    }
}

/// The settings and the meter of one strip (one M470F channel).
///
/// Why: POST changes it, the save keeps it, and the worker mixes it in each block.
#[derive(Clone)]
pub struct Strip {
    /// The id of the input flow ("": none).
    pub flow: String,
    /// The last known name of the input flow.
    pub label: String,
    /// SENS, the input trim, dB (`SENS_RANGE`).
    pub sens_db: f64,
    /// EQ, COMPRESSOR switched in.
    pub ins: [bool; 2],
    /// The INSERT point is in (after the COMPRESSOR, before the fader).
    pub point: bool,
    /// The label of the return while a signal comes back ("" if not).
    pub ins_label: String,
    /// The fader, dB (`FADER_RANGE`; 0 is unity, the bottom is off).
    pub level_db: f64,
    /// PAN: −1 left … +1 right.
    pub pan: f64,
    /// PUSH, the depth: −1 closer … +1 away. PULL, the height: −1 pull down … +1 pull up (user, 2026-12-09: "we need push
    /// that is depth far and near", "PAN PUSH and not lift PULL", "pull up and pull down", "closer and away"). The rack
    /// keeps them for the placement and an immersive mix. They do not change a gain here.
    pub push: f64,
    /// PICK on the face: the height (see `push`).
    pub pull: f64,
    /// CH ON.
    pub on: bool,
    /// SOLO (solo in place).
    pub solo: bool,
    /// Assigned to MASTER 1 (left).
    pub m1: bool,
    /// Assigned to MASTER 2 (right).
    pub m2: bool,
    /// Assigned to SUB 1 … 8 (odd: the left share, even: the right share).
    pub subs: [bool; SUBS],
    /// The GCA the strip is on: 1 … 8, 0 for none (user, 2026-12-13: "this is assigning it to a GCA").
    pub gca: usize,
    /// The sends to AUX 1 … 8.
    pub aux: [Aux; AUXES],
    /// The peak of each channel after the fader, for the meter.
    peak: Vec<f32>,
    /// The coefficients now (ramped to their targets).
    g: [f64; NC],
    /// The gain of SENSITIVITY now (ramped).
    gs: f64,
}

impl Strip {
    /// Makes a strip with the defaults: no flow, 0 dB, pan centre, CH ON, M1 and M2, EQ in, COMPRESSOR out.
    ///
    /// Why: the rack starts with STRIPS (128) new strips, and an older file leaves the rest new.
    pub fn new() -> Strip {
        Strip {
            flow: String::new(),
            label: String::new(),
            sens_db: 0.0,
            // The EQ is in from the start, between the router and the fader (user, 2026-12-10: "the EQs are inserted
            // between the router and the fader"). The IN key of the module is the bypass. The COMPRESSOR is out
            // (M466 … M466.4 are also in the COMPRESSOR rack).
            ins: [true, false],
            point: false,
            ins_label: String::new(),
            level_db: 0.0,
            pan: 0.0,
            push: 0.0,
            pull: 0.0,
            on: true,
            solo: false,
            m1: true,
            m2: true,
            subs: [false; SUBS],
            gca: 0,
            aux: [Aux { level_db: AUX_RANGE[0], pre: false, on: true }; AUXES],
            peak: Vec::new(),
            g: [0.0; NC],
            gs: 1.0,
        }
    }
    /// Gives the gain after the fader: the fader × CH ON. Why: the bus coefficients and the meter use it.
    pub fn post(&self) -> f64 {
        if self.on { fader_gain(self.level_db) } else { 0.0 }
    }
    /// Gives the coefficient of each bus when no strip is soloed. Why: the tests and callers without SOLO use it.
    pub fn coefs(&self) -> [f64; NC] {
        self.coefs_with(false)
    }
    /// Gives the coefficient of each bus: [0, 1] master L / R from the left / right shares, [2 … 9] sub 1 … 8,
    /// [10 … 17] aux 1 … 8 (from the mono sum).
    ///
    /// `any_solo`: a strip is soloed. Then a strip that is not soloed is muted on MASTER and SUB (solo in place). Its
    /// AUX sends stay.
    ///
    /// Why: the worker ramps each coefficient to this target.
    pub fn coefs_with(&self, any_solo: bool) -> [f64; NC] {
        self.coefs_gca(any_solo, 1.0)
    }
    /// The same as `coefs_with`, with the gain `gca` of the strip's GCA master on the fader: MASTER, SUB and the
    /// post-fader sends follow it; the pre-fader sends do not (as a VCA). Why: the worker mixes with it.
    pub fn coefs_gca(&self, any_solo: bool, gca: f64) -> [f64; NC] {
        let f = self.post() * gca;
        let bus = if any_solo && !self.solo { 0.0 } else { f };
        let (gl, gr) = pan_law(self.pan);
        let mut c = [0.0; NC];
        c[0] = if self.m1 { gl * bus } else { 0.0 };
        c[1] = if self.m2 { gr * bus } else { 0.0 };
        for (k, on) in self.subs.iter().enumerate() {
            c[2 + k] = if *on { if k % 2 == 0 { gl * bus } else { gr * bus } } else { 0.0 };
        }
        for (j, a) in self.aux.iter().enumerate() {
            let at = if a.pre { if self.on { 1.0 } else { 0.0 } } else { f };
            c[AUX0 + j] = if a.live() { aux_gain(a.level_db) * at } else { 0.0 };
        }
        c
    }
}

/// The number of sub-groups (M473): eight summing points.
pub const GROUPS: usize = 8;

/// The settings and the meter of one sub-group (one M473).
///
/// Why: POST changes it, the save keeps it, and the worker mixes it in each block.
#[derive(Clone)]
pub struct Group {
    /// The id of the flow added beside SUB n ("": SUB n only).
    pub flow: String,
    /// The last known name of that flow.
    pub label: String,
    /// The number of channels of the flow when it opened (0: not open).
    pub channels: usize,
    /// EQ, COMPRESSOR switched in (on the folded stereo). Both are in from the start (their modules are the groups' own).
    pub ins: [bool; 2],
    /// The INSERT point is in (after the COMPRESSOR, before the level).
    pub point: bool,
    /// The label of the return while a signal comes back ("" if not).
    pub ins_label: String,
    /// The fader, dB (`FADER_RANGE`; 0 is unity, the bottom is off).
    pub level_db: f64,
    /// The ON key.
    pub on: bool,
    /// Assigned to MASTER 1 (left).
    pub m1: bool,
    /// Assigned to MASTER 2 (right).
    pub m2: bool,
    /// The sends to AUX 1 … 8.
    pub aux: [Aux; AUXES],
    /// The peak of each channel after the level, for the meter.
    peak: Vec<f32>,
    /// The coefficients now (ramped to their targets).
    g: [f64; NC],
}

impl Group {
    /// Makes a sub-group with the defaults: no flow, 0 dB, ON, M1 and M2, EQ and COMPRESSOR in. Why: the rack starts so.
    pub fn new() -> Group {
        Group { flow: String::new(), label: String::new(), channels: 0, ins: [true; 2], point: false, ins_label: String::new(), level_db: 0.0, on: true, m1: true, m2: true,
            aux: [Aux { level_db: AUX_RANGE[0], pre: false, on: true }; AUXES], peak: Vec::new(), g: [0.0; NC] }
    }
    /// Gives the gain after the level: the level × ON. Why: the bus coefficients and the meter use it.
    pub fn post(&self) -> f64 {
        if self.on { fader_gain(self.level_db) } else { 0.0 }
    }
    /// Gives the coefficient of each bus: the masters from the left / right of the fold at the level (no pan), the auxes
    /// from its mono sum. A group never goes onto the subs. Why: the worker ramps each coefficient to this target.
    pub fn coefs(&self) -> [f64; NC] {
        let f = self.post();
        let mut c = [0.0; NC];
        c[0] = if self.m1 { f } else { 0.0 };
        c[1] = if self.m2 { f } else { 0.0 };
        for (j, a) in self.aux.iter().enumerate() {
            let at = if a.pre { if self.on { 1.0 } else { 0.0 } } else { f };
            c[AUX0 + j] = if a.live() { aux_gain(a.level_db) * at } else { 0.0 };
        }
        c
    }
}

/// The same as `Group::new`.
impl Default for Group {
    fn default() -> Group {
        Group::new()
    }
}

/// The same as `Strip::new`.
impl Default for Strip {
    fn default() -> Strip {
        Strip::new()
    }
}

/// An AUX master (M479): its level and ON.
///
/// Why: the user asked for it (user, 2026-12-09: "aux 1234 need an M479 aux summing module").
#[derive(Clone, Copy)]
pub struct AuxMaster {
    /// The level, dB (`AUX_RANGE`; the bottom is off).
    pub level_db: f64,
    /// The ON key.
    pub on: bool,
}
impl AuxMaster {
    /// Gives the gain of the AUX master: the level × ON. Why: the worker ramps each AUX to it.
    pub fn gain(&self) -> f64 {
        if self.on { aux_gain(self.level_db) } else { 0.0 }
    }
}
/// The AUX master at the start: 0 dB, ON.
pub(crate) const AUX_MASTER0: AuxMaster = AuxMaster { level_db: 0.0, on: true };

/// A GCA master (M470G): its level and ON, a gain on the fader of each strip assigned to it.
///
/// Why: the user asked for it (user, 2026-12-13: "this is assigning it to a GCA.... there should be 8 GCA to start").
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gca {
    /// The fader, dB (`FADER_RANGE`; 0 is unity, the bottom is off).
    pub level_db: f64,
    /// The ON key. Off mutes each strip on the GCA.
    pub on: bool,
}
impl Gca {
    /// Gives the gain of the GCA: the level × ON (−80 dB is off). Why: the worker multiplies the strips' faders by it.
    pub fn gain(&self) -> f64 {
        if self.on { fader_gain(self.level_db) } else { 0.0 }
    }
}
/// The GCA master at the start: 0 dB, ON (a strip on it sounds as before).
pub(crate) const GCA0: Gca = Gca { level_db: 0.0, on: true };
/// Gives the gain of strip `s`'s GCA (1 for none). Why: the worker and the meter.
pub(crate) fn gca_gain(gcas: &[Gca; GCAS], s: &Strip) -> f64 {
    if s.gca == 0 { 1.0 } else { gcas.get(s.gca - 1).map_or(1.0, Gca::gain) }
}

/// The state of the whole rack. Why: the API, the save, the inserts and the worker share it under one lock.
struct Rack {
    aux_masters: [AuxMaster; AUXES],
    /// The GCA masters (M470G).
    gcas: [Gca; GCAS],
    /// The gains of the AUX masters now (ramped).
    aux_g: [f64; AUXES],
    strips: Vec<Strip>,
    groups: Vec<Group>,
    bus_peak: [Vec<f32>; 3],
    outs: [Option<Arc<MxlFlow>>; 3],
    /// The summing outputs that the rack made on demand (SUB 1 … 8, AUX 1 … 8).
    dyn_outs: [Option<Arc<MxlFlow>>; DYN],
    /// The insert sends of each strip (EQ, COMPRESSOR, INSERT), then of each sub-group (at STRIPS + g).
    sends: Vec<[Option<Arc<MxlFlow>>; W]>,
    error: String,
}

/// Gives the state of the rack. Why: one state for the API and the worker thread.
fn rack() -> &'static Mutex<Rack> {
    static S: OnceLock<Mutex<Rack>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Rack::new()))
}

impl Rack {
    /// Makes a rack with the defaults: STRIPS (128) new strips, eight new sub-groups, the AUX masters at 0 dB, no flows.
    ///
    /// Why: `rack` starts with it, and the tests of the reply build their own rack with it.
    fn new() -> Rack {
        Rack { aux_masters: [AUX_MASTER0; AUXES], gcas: [GCA0; GCAS], aux_g: [1.0; AUXES], strips: (0..STRIPS).map(|_| Strip::new()).collect(), groups: (0..GROUPS).map(|_| Group::new()).collect(), bus_peak: Default::default(), outs: Default::default(), dyn_outs: Default::default(), sends: (0..STRIPS + GROUPS).map(|_| Default::default()).collect(), error: String::new() }
    }
}

/// Which INTERCOM talk flows (wbs-coms-aux1 … 4) the worker reads now. Why: the signal path of the AUX lists only the
/// talk that reaches the bus. The worker sets it; `status` gives it as `aux_masters[k].talk`.
static TALK: [AtomicBool; AUXES] = [const { AtomicBool::new(false) }; AUXES];

/// The revision of the flows and the inserts. Why: POST adds 1 at a change, and the worker then opens the new flows.
static REV: AtomicU64 = AtomicU64::new(0);

/// Gives each peak in dBFS, to 0.1 dB (−120 for silence). Why: GET /api/faders shows the levels in dBFS.
fn db(v: &[f32]) -> Vec<f64> {
    v.iter().map(|p| if *p > 1e-6 { (20.0 * p.log10() as f64 * 10.0).round() / 10.0 } else { -120.0 }).collect()
}

/// Gives the GET /api/faders reply: the channels, the groups, the AUX masters, the buses, the summing outputs and the
/// error.
///
/// Why: the face polls it, and the signal path and the parameters read it.
pub fn status() -> Value {
    serde_json::to_value(reply(&lock(rack()))).unwrap_or_default()
}

/// Gives the typed reply of rack `r` (types.rs). Why: `status` serves it as JSON, and the tests check its JSON.
fn reply(r: &Rack) -> types::Faders {
    let aux = |a: &[Aux; AUXES]| a.iter().map(|a| types::Aux { level_db: a.level_db, pre: a.pre, on: a.on }).collect::<Vec<_>>();
    let channels = r
        .strips
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let w = if stereo(k) { 2 } else { 1 };
            let mut d = db(&s.peak);
            d.resize(w, -120.0);
            types::FaderCh {
                ch: k + 1, stereo: stereo(k), flow: s.flow.clone(), label: s.label.clone(), sens_db: s.sens_db, filt: s.ins[0], comp: s.ins[1],
                filt_module: insert_module(k, 0), comp_module: insert_module(k, 1), ins: s.point, ins_send: ins_send_flow(k), ins_ret: ins_ret_flow(k), ins_label: s.ins_label.clone(),
                level_db: s.level_db, pan: s.pan, push: s.push, pull: s.pull, on: s.on, solo: s.solo, m1: s.m1, m2: s.m2, subs: s.subs.to_vec(), gca: s.gca, aux: aux(&s.aux), dbfs: d,
            }
        })
        .collect();
    let bus = |i: usize| {
        let mut d = db(&r.bus_peak[i]);
        d.resize(OUTS[i].2, -120.0);
        types::Bus { flow: OUTS[i].0.to_string(), dbfs: d }
    };
    let outs = (0..DYN)
        .filter(|j| r.dyn_outs[*j].is_some())
        .map(|j| {
            let (flow, label) = dyn_out(j);
            types::SumOut { flow, label, bus: if j < SUBS { types::OutBus::Sub } else { types::OutBus::Aux }, n: if j < SUBS { j + 1 } else { j - SUBS + 1 } }
        })
        .collect();
    let groups = r
        .groups
        .iter()
        .enumerate()
        .map(|(k, g)| {
            let mut d = db(&g.peak);
            d.resize(if g.flow.is_empty() { 1 } else { g.channels.max(1) }, -120.0);
            types::Group {
                group: k + 1, sub: k + 1, flow: g.flow.clone(), label: if g.flow.is_empty() { format!("SUB {}", k + 1) } else { g.label.clone() }, channels: if g.flow.is_empty() { 1 } else { g.channels },
                filt: g.ins[0], comp: g.ins[1], filt_module: group_insert_module(k, 0), comp_module: group_insert_module(k, 1), ins: g.point, ins_send: group_ins_send_flow(k), ins_ret: group_ins_ret_flow(k), ins_label: g.ins_label.clone(),
                level_db: g.level_db, on: g.on, m1: g.m1, m2: g.m2, aux: aux(&g.aux), dbfs: d,
            }
        })
        .collect();
    let aux_masters = r.aux_masters.iter().zip(&TALK).map(|(a, t)| types::AuxMaster { level_db: a.level_db, on: a.on, talk: t.load(Ordering::Relaxed) }).collect();
    let gcas = r.gcas.iter().enumerate().map(|(j, g)| types::Gca { gca: j + 1, level_db: g.level_db, on: g.on, strips: r.strips.iter().enumerate().filter(|(_, s)| s.gca == j + 1).map(|(k, _)| k + 1).collect() }).collect();
    types::Faders { channels, groups, aux_masters, gcas, buses: types::Buses { master: bus(0), sub: bus(1), aux: bus(2) }, outs, error: r.error.clone() }
}

/// Gives the devices of the rack (GET /api/plugins): the 128 M470F channels, the eight M473 sub-groups, then the
/// buses MASTER, SUB 1 … 8, AUX 1 … 8 (with its M479), then the eight M470G GCAs.
///
/// Why: the host lists each device of each plugin. It is fast: it only reads the rack under its lock.
pub fn devices() -> Vec<wbs_plugin::Device> {
    devices_of(&lock(rack()))
}

/// Gives the devices of the rack `r`. Why: `devices` calls it under the lock.
fn devices_of(r: &Rack) -> Vec<wbs_plugin::Device> {
    use wbs_plugin::Device;
    let sends = |slot: usize| -> Vec<String> { r.sends.get(slot).map(|a| a.iter().flatten().map(|f| f.flow_id.clone()).collect()).unwrap_or_default() };
    let ep = |id: &str| vec![format!("/api/faders#{id}")];
    let mut v = Vec::new();
    for (k, s) in r.strips.iter().enumerate() {
        let mut reads: Vec<String> = Vec::new();
        if !s.flow.is_empty() {
            reads.push(s.flow.clone());
            reads.extend((0..2).filter(|w| s.ins[*w]).map(|w| rack_out(&insert_module(k, w))));
        }
        if s.point {
            reads.push(ins_ret_flow(k));
        }
        let id = format!("ch{}", k + 1);
        v.push(Device {
            label: format!("M470F CH {}", k + 1),
            kind: "channel".into(),
            on: s.on,
            writes: sends(k),
            reads,
            endpoints: ep(&id),
            extra: json!({"level_db": s.level_db, "pan": s.pan, "solo": s.solo, "m1": s.m1, "m2": s.m2, "subs": s.subs, "filt": s.ins[0], "comp": s.ins[1], "ins": s.point}),
            id,
        });
    }
    for (g, x) in r.groups.iter().enumerate() {
        let mut reads: Vec<String> = Vec::new();
        if !x.flow.is_empty() {
            reads.push(x.flow.clone());
        }
        reads.extend((0..2).filter(|w| x.ins[*w]).map(|w| rack_out(&group_insert_module(g, w))));
        if x.point {
            reads.push(group_ins_ret_flow(g));
        }
        let id = format!("sg{}", g + 1);
        v.push(Device {
            label: format!("M473 SUB-GROUP {}", g + 1),
            kind: "bus".into(),
            on: x.on,
            writes: sends(STRIPS + g),
            reads,
            endpoints: ep(&id),
            extra: json!({"level_db": x.level_db, "m1": x.m1, "m2": x.m2, "channels": x.channels}),
            id,
        });
    }
    v.push(Device {
        id: "master".into(),
        label: OUTS[0].1.into(),
        kind: "bus".into(),
        on: r.outs[0].is_some(),
        writes: vec![OUTS[0].0.into()],
        endpoints: ep("master"),
        extra: json!({"channels": OUTS[0].2}),
        ..Default::default()
    });
    for j in 0..DYN {
        let (flow, label) = dyn_out(j);
        let (bus, n) = if j < SUBS { (1, j + 1) } else { (2, j - SUBS + 1) };
        let mut writes = vec![OUTS[bus].0.to_string()];
        if r.dyn_outs[j].is_some() {
            writes.push(flow.clone());
        }
        let id = if bus == 1 { format!("sub{n}") } else { format!("aux{n}") };
        let mut d = Device { label, kind: "bus".into(), on: r.outs[bus].is_some(), writes, endpoints: ep(&id), extra: json!({"summing_out": flow, "open": r.dyn_outs[j].is_some()}), id, ..Default::default() };
        if bus == 2 {
            let m = r.aux_masters[n - 1];
            d.on &= m.on;
            d.reads = vec![format!("wbs-coms-aux{n}")];
            d.extra["level_db"] = json!(m.level_db);
            d.endpoints.push(format!("/api/faders#aux_master{n}"));
        }
        v.push(d);
    }
    // A GCA carries no audio. Its device names what its strips hear and the buses that they feed, so that its board has
    // meters. No strip on it: no flow.
    for (j, g) in r.gcas.iter().enumerate() {
        let on: Vec<usize> = (0..STRIPS).filter(|k| r.strips[*k].gca == j + 1).collect();
        let mut reads: Vec<String> = Vec::new();
        for s in on.iter().map(|k| &r.strips[*k]).filter(|s| !s.flow.is_empty()) {
            if !reads.contains(&s.flow) {
                reads.push(s.flow.clone());
            }
        }
        let feeds = |bus: fn(&Strip) -> bool| on.iter().any(|k| bus(&r.strips[*k]));
        let mut writes: Vec<String> = Vec::new();
        if feeds(|s| s.m1 || s.m2) {
            writes.push(OUTS[0].0.into());
        }
        if feeds(|s| s.subs.contains(&true)) {
            writes.push(OUTS[1].0.into());
        }
        let id = format!("gca{}", j + 1);
        v.push(Device {
            label: format!("M470G GCA {}", j + 1),
            kind: "gca".into(),
            on: g.on && !on.is_empty(),
            writes,
            reads,
            endpoints: ep(&id),
            extra: json!({"level_db": g.level_db, "strips": on.len()}),
            id,
        });
    }
    v
}

/// Tells if `v` is an output of the rack: a transmitter, a summing output or an insert send (wbs-faders-filt-<n>,
/// -comp-<n>, -ins-<n>, -gfilt-<n>, -gcomp-<n>, -gins-<n>).
///
/// Why: a strip or a sub-group must not take one of them (a loop). SUB n goes to M473 n directly, not over a flow.
fn own_out(v: &str) -> bool {
    OUTS.iter().any(|o| o.0 == v)
        || (0..DYN).any(|j| dyn_out(j).0 == v)
        || (0..STRIPS).any(|k| (0..W).any(|w| Slot::Strip(k).send(w) == v))
        || (0..GROUPS).any(|g| (0..W).any(|w| Slot::Group(g).send(w) == v))
}

/// Applies a change to one send `x` (AUX n of a strip or a sub-group). Why: both have the same four sends.
fn apply_aux(x: &mut Aux, level_db: Option<f64>, pre: Option<bool>, on: Option<bool>) {
    if let Some(l) = level_db {
        x.level_db = l;
    }
    if let Some(p) = pre {
        x.pre = p;
    }
    if let Some(o) = on {
        x.on = o;
    }
}

/// Applies a POST for one sub-group: its flow, level, ON, M1, M2, inserts. A changed insert is wired or let go after
/// the lock.
///
/// Why: `post` sends each `GroupSet` here.
fn post_group(b: GroupSet) {
    let k = b.group - 1;
    let mut switched = Vec::new();
    {
        let mut r = lock(rack());
        let g = &mut r.groups[k];
        if let Some(l) = b.level_db {
            g.level_db = l;
        }
        for (v, s) in [(b.on, &mut g.on), (b.m1, &mut g.m1), (b.m2, &mut g.m2)] {
            if let Some(v) = v {
                *s = v;
            }
        }
        for (w, v) in [b.filt, b.comp].into_iter().enumerate() {
            if let Some(on) = v {
                if g.ins[w] != on {
                    g.ins[w] = on;
                    switched.push((w, on));
                }
            }
        }
        if let Some(on) = b.ins {
            if g.point != on {
                g.point = on;
                g.ins_label.clear();
                switched.push((2, on));
            }
        }
        if let Some(f) = b.flow {
            if g.flow != f {
                g.flow = f;
                g.label.clear();
                g.channels = 0;
                g.peak.clear();
                REV.fetch_add(1, Ordering::AcqRel);
            }
        }
    }
    if !switched.is_empty() {
        REV.fetch_add(1, Ordering::AcqRel);
    }
    for (w, on) in switched {
        link(Slot::Group(k), w, on);
    }
}

/// Applies a POST for one strip: its flow, fader, PAN / PUSH / PICK, SENS, inserts, keys and SUB assigns. A changed
/// insert is wired or let go after the lock.
///
/// Why: `post` sends each `ChSet` here.
fn post_strip(b: ChSet) {
    let k = b.ch - 1;
    let ins = [b.filt, b.comp, b.ins];
    let mut r = lock(rack());
    let was: [bool; W] = std::array::from_fn(|w| Slot::Strip(k).wired(&r, w));
    let s = &mut r.strips[k];
    if let Some(f) = b.flow {
        if s.flow != f {
            s.flow = f;
            s.label.clear();
            s.peak.clear();
            REV.fetch_add(1, Ordering::AcqRel);
        }
    }
    if let Some(l) = b.level_db {
        s.level_db = l;
    }
    if let Some(x) = b.sens_db {
        s.sens_db = x;
    }
    let mut switched = false;
    for (w, v) in ins.iter().enumerate() {
        if let Some(on) = *v {
            let cur = if w < 2 { &mut s.ins[w] } else { &mut s.point };
            if *cur != on {
                *cur = on;
                switched = true;
            }
        }
    }
    if ins[2] == Some(false) {
        s.ins_label.clear();
    }
    if switched {
        REV.fetch_add(1, Ordering::AcqRel);
    }
    for (v, x) in [(b.pan, &mut s.pan), (b.push, &mut s.push), (b.pull, &mut s.pull)] {
        if let Some(v) = v {
            *x = v;
        }
    }
    for (v, x) in [(b.on, &mut s.on), (b.solo, &mut s.solo), (b.m1, &mut s.m1), (b.m2, &mut s.m2)] {
        if let Some(v) = v {
            *x = v;
        }
    }
    if let Some(x) = b.subs {
        s.subs = x.applied(s.subs);
    }
    if let Some(x) = b.gca {
        s.gca = x;
    }
    // Wire or let go each insert whose switch or assignment changed. A channel that gets a flow takes its inserts.
    // A channel without a flow gives them back.
    let now: [bool; W] = std::array::from_fn(|w| Slot::Strip(k).wired(&r, w));
    drop(r);
    for w in (0..W).filter(|&w| was[w] != now[w]) {
        link(Slot::Strip(k), w, now[w]);
    }
}

/// Applies POST /api/faders: one sub-group (`group`), one AUX master (`aux_master`), or one strip (`ch`) or one of its
/// AUX sends (`ch` + `aux`). Saves, then gives the status.
///
/// Why: the face, the parameters (IS-07, IS-12, the API card, LOGIC) and scripts change the rack through it. The body
/// is read into its typed form first (body.rs), so the schema of the face holds every key that is read.
pub fn post(d: &Map<String, Value>) -> Result<Value, String> {
    match body::parse(d)? {
        FadersPost::Group(b) => post_group(b),
        FadersPost::GroupAux(b) => apply_aux(&mut lock(rack()).groups[b.group - 1].aux[b.aux - 1], b.level_db, b.pre, b.on),
        FadersPost::AuxMaster(b) => {
            let mut r = lock(rack());
            let m = &mut r.aux_masters[b.aux_master - 1];
            if let Some(l) = b.level_db {
                m.level_db = l;
            }
            if let Some(o) = b.on {
                m.on = o;
            }
        }
        FadersPost::Gca(b) => {
            let mut r = lock(rack());
            let m = &mut r.gcas[b.gca - 1];
            if let Some(l) = b.level_db {
                m.level_db = l;
            }
            if let Some(o) = b.on {
                m.on = o;
            }
        }
        FadersPost::ChAux(b) => apply_aux(&mut lock(rack()).strips[b.ch - 1].aux[b.aux - 1], b.level_db, b.pre, b.on),
        FadersPost::Ch(b) => post_strip(b),
    }
    save();
    Ok(status())
}

/// Set when the rack started. Why: `start` must run only once.
static STARTED: OnceLock<()> = OnceLock::new();

/// Starts the rack: it restores the saved settings, starts the worker thread, and wires the saved inserts again.
/// A second call does nothing.
///
/// Why: plugin.rs calls it when the MXL engine is up, so that the rack receives and transmits again as it was saved.
pub fn start() {
    if STARTED.set(()).is_err() {
        return;
    }
    restore();
    REV.fetch_add(1, Ordering::AcqRel);
    std::thread::Builder::new().name("faders".into()).spawn(worker).ok();
    // Wire the saved inserts (and the sends of the INSERT points) to their modules again, 2 s later, when the racks are up.
    wbs_plugin::spawn_named("faders-inserts", || {
        std::thread::sleep(Duration::from_secs(2));
        let on: Vec<(Slot, usize)> = {
            let r = lock(rack());
            (0..STRIPS).map(Slot::Strip).chain((0..GROUPS).map(Slot::Group)).flat_map(|at| (0..W).map(move |w| (at, w))).filter(|&(at, w)| at.wired(&r, w)).collect()
        };
        for (at, w) in on {
            link(at, w, true);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{load_groups, load_into};

    /// Checks that the devices list has the 128 channels, the 8 sub-groups, then MASTER, SUB 1 … 8, AUX 1 … 8 and the 8 GCAs.
    #[test]
    fn devices_channels_groups_buses() {
        let d = devices();
        let ids: Vec<&str> = d.iter().map(|x| x.id.as_str()).collect();
        let mut want: Vec<String> = (1..=STRIPS).map(|n| format!("ch{n}")).collect();
        want.extend((1..=GROUPS).map(|n| format!("sg{n}")));
        want.push("master".into());
        want.extend((1..=SUBS).map(|n| format!("sub{n}")));
        want.extend((1..=AUXES).map(|n| format!("aux{n}")));
        want.extend((1..=GCAS).map(|n| format!("gca{n}")));
        assert_eq!(ids, want);
        assert!(d[..STRIPS].iter().all(|x| x.kind == "channel"));
        let buses = d.len() - GCAS;
        assert!(d[STRIPS..buses].iter().all(|x| x.kind == "bus"));
        assert!(d[buses..].iter().all(|x| x.kind == "gca"));
        assert_eq!(d.iter().find(|x| x.id == "aux2").unwrap().writes[0], "wbs-faders-aux");
    }

    /// Checks that a GCA names the flows of its strips once and the buses that they feed, and nothing without a strip.
    #[test]
    fn a_gca_names_the_flows_of_its_strips() {
        let mut r = Rack::new();
        let gca = |r: &Rack, n: usize| devices_of(r).into_iter().find(|d| d.id == format!("gca{n}")).unwrap();
        assert!(!gca(&r, 2).on && gca(&r, 2).reads.is_empty() && gca(&r, 2).writes.is_empty());
        for k in [0, 4] {
            r.strips[k].gca = 2;
            r.strips[k].flow = "src-1".into();
        }
        let d = gca(&r, 2);
        assert_eq!((d.on, d.reads, d.writes), (true, vec!["src-1".to_string()], vec![OUTS[0].0.to_string()]));
        r.strips[4].subs[0] = true;
        assert_eq!(gca(&r, 2).writes, [OUTS[0].0, OUTS[1].0]);
        r.gcas[1].on = false;
        assert!(!gca(&r, 2).on);
        assert!(gca(&r, 1).reads.is_empty(), "the other GCAs stay empty");
    }

    /// Mixes one sample of strip `s` onto new buses. Why: most tests need one sample only.
    fn run(s: &Strip, l: f64, r: f64) -> [Vec<Vec<f64>>; 3] {
        let mut buses: [Vec<Vec<f64>>; 3] = std::array::from_fn(|i| vec![vec![0.0; 1]; OUTS[i].2]);
        apply(&[l], &[r], &[s.coefs()], &mut buses);
        buses
    }

    /// Checks the fold to stereo, the coefficients of a group, its summing outputs and `own_out`.
    #[test]
    fn sub_groups_fold_and_route() {
        // 5.1: L R C LFE Ls Rs → left = L + C/√2 + Ls/√2, no LFE.
        let b = vec![vec![1.0], vec![0.0], vec![1.0], vec![9.0], vec![1.0], vec![0.0]];
        let (l, r) = fold(&b, 1);
        let c = std::f64::consts::FRAC_1_SQRT_2;
        assert!((l[0] - (1.0 + 2.0 * c)).abs() < 1e-12 && (r[0] - c).abs() < 1e-12);
        // Mono goes to both sides.
        let (l, r) = fold(&[vec![0.5]], 1);
        assert_eq!((l[0], r[0]), (0.5, 0.5));
        // A group goes onto the masters at its level, without pan. Its aux takes its mono sum.
        let mut g = Group::new();
        g.aux[1] = Aux { level_db: 0.0, pre: false, on: true };
        let k = g.coefs();
        assert_eq!((k[0], k[1]), (1.0, 1.0));
        assert_eq!(k[AUX0 + 1], 1.0);
        assert!(k[2..AUX0].iter().all(|x| *x == 0.0), "never onto the subs");
        g.on = false;
        assert!(g.coefs().iter().all(|x| *x == 0.0), "OFF: nothing post");
        // Its aux makes the summing output of the aux.
        let w = dyn_wanted(&[], &[Group::new()]);
        assert!(w.iter().all(|x| !x), "nothing sent yet");
        let mut g2 = Group::new();
        g2.flow = "x".into();
        g2.aux[3] = Aux { level_db: -6.0, pre: true, on: true };
        assert!(dyn_wanted(&[], &[g2])[SUBS + 3]);
        assert!(own_out("wbs-faders-master") && own_out("wbs-faders-a2") && own_out("wbs-faders-sub") && own_out("wbs-faders-s3") && !own_out("wbs-place-mix"));
    }

    /// Checks the constant-power pan law, the limits of the fader, and that CH ON off mutes after the fader.
    #[test]
    fn the_pan_law() {
        let (l, r) = pan_law(0.0);
        assert!((20.0 * l.log10() + 3.0103).abs() < 1e-3 && (l - r).abs() < 1e-12, "−3 dB each at the centre");
        let (l, r) = pan_law(-1.0);
        assert!((l - 1.0).abs() < 1e-12 && r.abs() < 1e-12, "hard left");
        let (l, r) = pan_law(1.0);
        assert!(l.abs() < 1e-12 && (r - 1.0).abs() < 1e-12, "hard right");
        for p in [-0.7, -0.2, 0.3, 0.9] {
            let (l, r) = pan_law(p);
            assert!((l * l + r * r - 1.0).abs() < 1e-12, "constant power");
        }
        assert_eq!(fader_gain(-80.0), 0.0, "the fader's bottom is off");
        assert_eq!(fader_gain(0.0), 1.0, "0 dB is unity, the −15 mark");
        assert!((20.0 * fader_gain(15.0).log10() - 15.0).abs() < 1e-9, "15 dB in hand at the top");
        assert_eq!(fader_gain(40.0), fader_gain(15.0), "no more than +15 dB");
        // CH ON off: nothing after the fader.
        let mut s = Strip::new();
        s.on = false;
        assert!(s.coefs()[..8].iter().all(|c| *c == 0.0));
    }

    /// Checks the SUB pairs (odd = left share, even = right share) and the master assigns M1 and M2.
    #[test]
    fn sub_pairing() {
        let mut s = Strip::new();
        s.m1 = false;
        s.m2 = false;
        s.subs = [true, true, false, true, true, false, false, true];
        s.pan = -1.0; // hard left: only the odd subs
        let b = run(&s, 1.0, 1.0);
        assert_eq!(b[0][0][0] + b[0][1][0], 0.0, "not on the master");
        assert!((b[1][0][0] - 1.0).abs() < 1e-12, "SUB 1 = the left share");
        assert!(b[1][1][0].abs() < 1e-12, "SUB 2 = the right share (none)");
        assert!(b[1][3][0].abs() < 1e-12 && (b[1][4][0] - 1.0).abs() < 1e-12, "SUB 4 right (none), SUB 5 left");
        assert_eq!(b[1][2][0], 0.0, "SUB 3 not assigned");
        assert!(b[1][7][0].abs() < 1e-12, "SUB 8 = the right share (none)");
        assert_eq!(b[1].len(), 8, "eight subs");
        // A stereo strip at the centre: left into the odd subs, right into the even subs.
        s.pan = 0.0;
        let b = run(&s, 1.0, 0.5);
        let c = std::f64::consts::FRAC_1_SQRT_2;
        assert!((b[1][0][0] - c).abs() < 1e-12 && (b[1][1][0] - 0.5 * c).abs() < 1e-12);
        // The master: M1 left, M2 right.
        s.m1 = true;
        let b = run(&s, 1.0, 0.5);
        assert!((b[0][0][0] - c).abs() < 1e-12 && b[0][1][0] == 0.0, "M2 off: nothing on the right");
    }

    /// Checks the AUX sends before and after the fader, their ON keys, and that CH ON mutes a PRE send.
    #[test]
    fn aux_pre_and_post() {
        let mut s = Strip::new();
        s.aux[0] = Aux { level_db: 0.0, pre: false, on: true };
        s.aux[1] = Aux { level_db: 0.0, pre: true, on: true };
        s.level_db = -6.0;
        let b = run(&s, 1.0, 0.0); // a stereo strip's mono sum: (1 + 0) / 2
        let f = fader_gain(-6.0);
        assert!((b[2][0][0] - 0.5 * f).abs() < 1e-12, "post: after the fader");
        assert!((b[2][1][0] - 0.5).abs() < 1e-12, "pre: before the fader");
        assert_eq!(b[2][2][0], 0.0, "AUX 3 at its bottom is off");
        s.level_db = FADER_RANGE[0];
        let b = run(&s, 1.0, 1.0);
        assert_eq!(b[2][0][0], 0.0, "post with the fader down");
        assert!((b[2][1][0] - 1.0).abs() < 1e-12, "pre still sends");
        s.aux[1].on = false;
        assert_eq!(run(&s, 1.0, 1.0)[2][1][0], 0.0, "an aux's ON off: silent");
        s.aux[1].on = true;
        s.on = false;
        assert_eq!(run(&s, 1.0, 1.0)[2][1][0], 0.0, "CH ON off mutes the pre send too");
    }

    /// Checks SOLO in place: only the soloed strips on MASTER and SUB, and the AUX sends stay.
    #[test]
    fn solo_in_place() {
        let mut a = Strip::new();
        let mut b = Strip::new();
        a.aux[0] = Aux { level_db: 0.0, pre: false, on: true };
        b.aux[0] = Aux { level_db: 0.0, pre: false, on: true };
        b.subs[0] = true;
        let mix = |a: &Strip, b: &Strip| {
            let any = a.solo || b.solo;
            let mut buses: [Vec<Vec<f64>>; 3] = std::array::from_fn(|i| vec![vec![0.0; 1]; OUTS[i].2]);
            apply(&[1.0], &[1.0], &[a.coefs_with(any)], &mut buses);
            apply(&[0.5], &[0.5], &[b.coefs_with(any)], &mut buses);
            buses
        };
        let c = std::f64::consts::FRAC_1_SQRT_2;
        let both = mix(&a, &b);
        assert!((both[0][0][0] - 1.5 * c).abs() < 1e-12, "both on the master");
        a.solo = true;
        let s = mix(&a, &b);
        assert!((s[0][0][0] - c).abs() < 1e-12 && (s[0][1][0] - c).abs() < 1e-12, "only the soloed one on the master");
        assert_eq!(s[1][0][0], 0.0, "the other muted on its SUB too");
        assert!((s[2][0][0] - 1.5).abs() < 1e-12, "AUX untouched by solo");
        a.solo = false;
        let back = mix(&a, &b);
        assert!((back[0][0][0] - 1.5 * c).abs() < 1e-12 && (back[1][0][0] - 0.5 * c).abs() < 1e-12, "un-solo: both again");
    }

    /// Checks that an older faders.json loads: six subs, auxes without ON, the default inserts.
    #[test]
    fn older_files_load() {
        let v = serde_json::json!({"channels": [{"flow": "x", "subs": [true, false, false, false, false, true], "aux": [{"level_db": -6.0, "pre": true}]}]});
        let mut strips = vec![Strip::new(), Strip::new()];
        load_into(&v, &mut strips);
        assert_eq!(strips[0].subs, [true, false, false, false, false, true, false, false], "six subs padded with off");
        assert!(strips[0].aux[0].on && strips[0].aux[0].pre && strips[0].aux[0].level_db == -6.0, "an aux without ON is on");
        assert_eq!(strips[1].flow, "", "a strip the file does not have stays new");
        assert!(strips[0].sens_db == 0.0 && strips[0].ins == [true, false], "an older file: SENS 0, EQ in, COMPRESSOR out");
        assert_eq!(strips[1].ins, [true, false], "a new strip: EQ in");
        let v = serde_json::json!({"channels": [{"flow": "x", "filt": false, "comp": true}]});
        load_into(&v, &mut strips);
        assert_eq!(strips[0].ins, [false, true], "a saved switch is kept");
    }

    /// Checks that an older file gives both group inserts in, and that saved switches stay.
    #[test]
    fn older_files_load_group_inserts() {
        // A file from before the sub-groups had inserts: both inserts are in, as for a new group.
        let v = serde_json::json!({"groups": [{"flow": "", "level_db": -3.0, "on": true, "m1": true, "m2": false}]});
        let mut groups = vec![Group::new(), Group::new()];
        load_groups(&v, &mut groups);
        assert_eq!(groups[0].ins, [true, true], "older file: EQ and COMPRESSOR in");
        assert!(groups[0].level_db == -3.0 && !groups[0].m2);
        assert_eq!(groups[1].ins, [true, true], "a new group: both in");
        let v = serde_json::json!({"groups": [{"filt": false, "comp": false}, {"filt": true, "comp": false}]});
        load_groups(&v, &mut groups);
        assert_eq!((groups[0].ins, groups[1].ins), ([false, false], [true, false]), "saved switches kept");
    }

    /// Checks the insert modules of each strip and group, the send names, the order and the SENSITIVITY limits.
    #[test]
    fn the_inserts() {
        assert_eq!(insert_module(0, 0), "M462B.11", "CH 1");
        assert_eq!(insert_module(7, 0), "M462B.18", "CH 8");
        assert_eq!(insert_module(8, 0), "M462A.11", "CH 9");
        assert_eq!(insert_module(15, 0), "M462A.18", "CH 16");
        assert_eq!(insert_module(16, 0), "M462.11", "CH 17");
        assert_eq!(insert_module(23, 0), "M462.18", "CH 24");
        assert_eq!(insert_module(0, 1), "M466");
        assert_eq!(insert_module(3, 1), "M466.4");
        assert_eq!(insert_module(9, 1), "M466.10");
        assert_eq!(insert_module(24, 0), "M462B.51", "CH 25");
        assert_eq!(insert_module(47, 0), "M462.58", "CH 48");
        assert_eq!(insert_module(24, 1), "M466.51", "CH 25");
        assert_eq!(insert_module(47, 1), "M466.74", "CH 48");
        assert_eq!(insert_module(48, 0), "M462B.149", "CH 49");
        assert_eq!(insert_module(56, 0), "M462A.157", "CH 57");
        assert_eq!(insert_module(64, 0), "M462.165", "CH 65");
        assert_eq!(insert_module(127, 0), "M462B.228", "CH 128");
        assert_eq!(insert_module(48, 1), "M466.149", "CH 49");
        assert_eq!(insert_module(127, 1), "M466.228", "CH 128");
        // No strip uses the copies of the sub-groups (.31 … .38) or of the INTERCOM (.41 … .48).
        let n = |id: String| id.rsplit_once('.').map(|(_, n)| n.parse::<usize>().unwrap()).unwrap_or(1);
        assert!((0..STRIPS).flat_map(|k| [insert_module(k, 0), insert_module(k, 1)]).all(|id| !(31..=48).contains(&n(id))));
        assert_eq!(rack_out("M406B.2"), "wbs-rack-m406b-2");
        assert_eq!(send_flow(0, 0), "wbs-faders-filt-1");
        assert_eq!(send_flow(9, 1), "wbs-faders-comp-10");
        // The order: SENS, EQ, COMPRESSOR, fader.
        assert_eq!(after_inserts(0, "in", [false, false]), "in", "straight");
        assert_eq!(after_inserts(0, "in", [true, false]), "wbs-rack-m462b-11");
        assert_eq!(after_inserts(0, "in", [false, true]), "wbs-rack-m466");
        assert_eq!(after_inserts(0, "in", [true, true]), "wbs-rack-m466", "the compressor last");
        assert_eq!(insert_feed(0, "in", [true, true], 1), "wbs-rack-m462b-11", "the comp's send carries the EQ's output");
        assert_eq!(insert_feed(0, "in", [false, true], 1), "in");
        assert_eq!(insert_feed(0, "in", [true, true], 0), "in", "the EQ is fed the input");
        // The modules of the sub-groups.
        assert_eq!((group_insert_module(0, 0), group_insert_module(7, 0)), ("M462B.31".to_string(), "M462B.38".to_string()));
        assert_eq!((group_insert_module(0, 1), group_insert_module(7, 1)), ("M466.31".to_string(), "M466.38".to_string()));
        assert_eq!((group_send_flow(0, 0), group_send_flow(7, 1)), ("wbs-faders-gfilt-1".to_string(), "wbs-faders-gcomp-8".to_string()));
        assert_eq!(Slot::Group(2).label(0), "M473 SUB-GROUP 3 EQ SEND");
        assert_eq!(Slot::Group(0).channels(), 2, "a group's send is its folded stereo");
        assert!(own_out("wbs-faders-gfilt-1") && own_out("wbs-faders-gcomp-8") && own_out("wbs-faders-filt-24") && !own_out("wbs-faders-gfilt-9"), "the sends are the rack's own");
        // Each id is a valid rack id (MODEL or MODEL.n, n 2 … 999: apps/racks valid_id).
        for id in (0..STRIPS).flat_map(|k| [insert_module(k, 0), insert_module(k, 1)]).chain((0..GROUPS).flat_map(|g| [group_insert_module(g, 0), group_insert_module(g, 1)])) {
            if let Some((_, n)) = id.split_once('.') {
                assert!((2..=999).contains(&n.parse::<u32>().unwrap()), "{id}");
            }
        }
        let all: std::collections::HashSet<String> = (0..STRIPS).flat_map(|k| [insert_module(k, 0), insert_module(k, 1)]).chain((0..GROUPS).flat_map(|g| [group_insert_module(g, 0), group_insert_module(g, 1)])).collect();
        assert_eq!(all.len(), (STRIPS + GROUPS) * 2, "no module wired twice");
        assert!((20.0 * sens_gain(6.0).log10() - 6.0).abs() < 1e-9);
        assert!((20.0 * sens_gain(40.0).log10() - 20.0).abs() < 1e-9, "no more than +20");
        assert!((20.0 * sens_gain(-40.0).log10() + 20.0).abs() < 1e-9, "no less than −20");
    }

    /// Checks the INSERT point sends, returns, labels and widths, and their load from a file.
    #[test]
    fn the_insert_points() {
        // Strips: the send has the width of the strip, and comes back from INS CH n of the ROUTER.
        assert_eq!(Slot::Strip(0).send(2), "wbs-faders-ins-1");
        assert_eq!(Slot::Strip(23).ret(2), "wbs-router-ins-ch-24");
        assert_eq!(Slot::Strip(2).label(2), "M470F CH 3 INSERT SEND");
        assert_eq!(Slot::Strip(0).channels(), 1);
        // Groups: 2 channels, back from INS SG n.
        assert_eq!(Slot::Group(0).send(2), "wbs-faders-gins-1");
        assert_eq!(Slot::Group(7).ret(2), "wbs-router-ins-sg-8");
        assert_eq!(Slot::Group(4).label(2), "M473 SUB-GROUP 5 INSERT SEND");
        // The EQ and COMPRESSOR returns are the outputs of the modules.
        assert_eq!(Slot::Group(0).ret(0), "wbs-rack-m462b-31");
        assert_eq!(Slot::Strip(8).ret(0), "wbs-rack-m462a-11");
        assert!(own_out("wbs-faders-ins-24") && own_out("wbs-faders-gins-8") && !own_out("wbs-router-ins-ch-1"), "the sends are the rack's own");
        // Out at the start. An older file: out. A saved switch stays.
        assert!(!Strip::new().point && !Group::new().point);
        let v = serde_json::json!({"channels": [{"flow": "x"}, {"ins": true}], "groups": [{"flow": ""}, {"ins": true}]});
        let mut strips = vec![Strip::new(), Strip::new()];
        let mut groups = vec![Group::new(), Group::new()];
        load_into(&v, &mut strips);
        load_groups(&v, &mut groups);
        assert!(!strips[0].point && strips[1].point && !groups[0].point && groups[1].point);
    }

    /// Checks the defaults of a new strip, and that each channel is mono.
    #[test]
    fn the_defaults() {
        let s = Strip::new();
        assert!(s.on && !s.solo && s.m1 && s.m2 && s.subs.iter().all(|b| !b) && s.level_db == 0.0 && s.pan == 0.0);
        assert!(s.aux.iter().all(|a| a.level_db == -60.0 && !a.pre && a.on));
        assert!((0..STRIPS).all(|k| !stereo(k)), "sixteen mono");
    }

    /// Checks that a summing output exists only while a strip sends to it.
    #[test]
    fn summing_outputs_only_while_routed() {
        let mut v: Vec<Strip> = (0..3).map(|_| Strip::new()).collect();
        assert!(dyn_wanted(&v, &[]).iter().all(|w| !w), "nothing routed, no summing outputs");
        v[1].subs[2] = true;
        v[2].aux[1].level_db = -10.0;
        let w = dyn_wanted(&v, &[]);
        assert!(w[2] && !w[0] && !w[1], "SUB 3 only");
        assert!(w[SUBS + 1] && !w[SUBS], "AUX 2 only (its level above off)");
        v[2].aux[1].on = false;
        assert!(!dyn_wanted(&v, &[])[SUBS + 1], "AUX 2 off: no output");
        assert_eq!(dyn_out(2).0, "wbs-faders-s3");
        assert_eq!(dyn_out(SUBS + 1), ("wbs-faders-a2".to_string(), "FADERS AUX 2".to_string()));
    }
}
