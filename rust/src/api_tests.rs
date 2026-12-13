// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of the typed GET /api/faders reply (types.rs, XTM.WBSps.ca#22).
//!
//! - `same_json_as_before`: the typed reply gives the same JSON as the `json!` reply before it, so the faces do not
//!   change.
//! - `schema_is_current`: schema/faders.schema.json is the schema of the reply now. A change to types.rs fails it until
//!   the file is written again: `WBS_SCHEMA_BLESS=1 cargo test -p wbs-faders schema_is_current`, then commit the file
//!   and run `node tools/gen-types.mjs` in the XTM.

use super::*;

/// Gives the reply of rack `r` as the `json!` code gave it before types.rs (kept here word for word).
///
/// Why: `same_json_as_before` compares the typed reply with it.
fn json_before(r: &Rack) -> Value {
    let channels: Vec<Value> = r
        .strips
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let w = if stereo(k) { 2 } else { 1 };
            let mut d = db(&s.peak);
            d.resize(w, -120.0);
            json!({"ch": k + 1, "stereo": stereo(k), "flow": s.flow, "label": s.label, "sens_db": s.sens_db, "filt": s.ins[0], "comp": s.ins[1],
                "filt_module": insert_module(k, 0), "comp_module": insert_module(k, 1), "ins": s.point, "ins_send": ins_send_flow(k), "ins_ret": ins_ret_flow(k), "ins_label": s.ins_label, "level_db": s.level_db, "pan": s.pan, "push": s.push, "pull": s.pull, "on": s.on, "solo": s.solo,
                "m1": s.m1, "m2": s.m2, "subs": s.subs, "aux": s.aux.iter().map(|a| json!({"level_db": a.level_db, "pre": a.pre, "on": a.on})).collect::<Vec<_>>(),
                "dbfs": d})
        })
        .collect();
    let bus = |i: usize| {
        let mut d = db(&r.bus_peak[i]);
        d.resize(OUTS[i].2, -120.0);
        json!({"flow": OUTS[i].0, "dbfs": d})
    };
    let outs: Vec<Value> = (0..DYN)
        .filter(|j| r.dyn_outs[*j].is_some())
        .map(|j| {
            let (flow, label) = dyn_out(j);
            json!({"flow": flow, "label": label, "bus": if j < SUBS { "sub" } else { "aux" }, "n": if j < SUBS { j + 1 } else { j - SUBS + 1 }})
        })
        .collect();
    let groups: Vec<Value> = r
        .groups
        .iter()
        .enumerate()
        .map(|(k, g)| {
            let mut d = db(&g.peak);
            d.resize(if g.flow.is_empty() { 1 } else { g.channels.max(1) }, -120.0);
            json!({"group": k + 1, "sub": k + 1, "flow": g.flow, "label": if g.flow.is_empty() { format!("SUB {}", k + 1) } else { g.label.clone() }, "channels": if g.flow.is_empty() { 1 } else { g.channels }, "filt": g.ins[0], "comp": g.ins[1], "filt_module": group_insert_module(k, 0), "comp_module": group_insert_module(k, 1), "ins": g.point, "ins_send": group_ins_send_flow(k), "ins_ret": group_ins_ret_flow(k), "ins_label": g.ins_label, "level_db": g.level_db, "on": g.on, "m1": g.m1, "m2": g.m2,
                "aux": g.aux.iter().map(|a| json!({"level_db": a.level_db, "pre": a.pre, "on": a.on})).collect::<Vec<_>>(), "dbfs": d})
        })
        .collect();
    let aux_masters: Vec<Value> = r.aux_masters.iter().zip(&TALK).map(|(a, t)| json!({"level_db": a.level_db, "on": a.on, "talk": t.load(Ordering::Relaxed)})).collect();
    json!({"channels": channels, "groups": groups, "aux_masters": aux_masters, "buses": {"master": bus(0), "sub": bus(1), "aux": bus(2)}, "outs": outs, "error": r.error})
}

/// Checks that the typed reply is the same JSON text (keys, order, numbers) as before, for a new rack and a changed one.
#[test]
fn same_json_as_before() {
    let mut r = Rack::new();
    let text = |r: &Rack| (serde_json::to_string(&reply(r)).unwrap(), serde_json::to_string(&json_before(r)).unwrap());
    let (now, before) = text(&r);
    assert_eq!(now, before);
    let s = &mut r.strips[2];
    s.flow = "wbs-test".into();
    s.label = "TEST".into();
    s.peak = vec![0.5];
    s.level_db = -6.5;
    s.subs[3] = true;
    s.aux[1] = Aux { level_db: -3.0, pre: true, on: false };
    let g = &mut r.groups[1];
    g.flow = "wbs-surround".into();
    g.label = "5.1".into();
    g.channels = 6;
    g.peak = vec![0.25; 6];
    r.aux_masters[3] = AuxMaster { level_db: -12.0, on: false };
    r.bus_peak[0] = vec![1.0, 0.1];
    r.error = "an error".into();
    let (now, before) = text(&r);
    assert_eq!(now, before);
}

/// Checks that a summing output gives `bus` as "sub" / "aux", as the `json!` reply did.
#[test]
fn sum_out_bus_names() {
    let o = types::SumOut { flow: "wbs-faders-a2".into(), label: "FADERS AUX 2".into(), bus: types::OutBus::Aux, n: 2 };
    assert_eq!(serde_json::to_value(&o).unwrap(), json!({"flow": "wbs-faders-a2", "label": "FADERS AUX 2", "bus": "aux", "n": 2}));
    assert_eq!(serde_json::to_value(types::OutBus::Sub).unwrap(), json!("sub"));
}

/// Checks that schema/faders.schema.json is the JSON Schema of the reply now (`WBS_SCHEMA_BLESS=1` writes it).
///
/// Why: the XTM makes the TypeScript types of the face from this file; a change here that is not committed would
/// leave the face on the old types.
#[test]
fn schema_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/faders.schema.json");
    let now = serde_json::to_string_pretty(&schemars::schema_for!(types::Faders)).unwrap() + "\n";
    if std::env::var("WBS_SCHEMA_BLESS").is_ok_and(|v| v == "1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &now).unwrap();
        return;
    }
    let stored = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(stored == now, "{} is not the schema of the reply now: WBS_SCHEMA_BLESS=1 cargo test -p wbs-faders schema_is_current, then node tools/gen-types.mjs in the XTM", path.display());
}
