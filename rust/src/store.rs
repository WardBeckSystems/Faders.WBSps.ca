// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The settings of the rack in faders.json, beside the log, with the loads of older files.
//!
//! Why a separate file: the save and the restore are one job, apart from the API and the mix. lib.rs calls `save`
//! after each POST and `restore` from `start`.

use crate::{own_out, rack, Aux, AuxMaster, Group, Strip, AUX_RANGE, FADER_RANGE, SENS_RANGE, SUBS};
use serde_json::{json, Value};
use std::path::PathBuf;
use wbs_rackio::lock;

/// Gives the path of faders.json, beside the log. Why: the settings stay with the other files of the Tap.
fn file() -> PathBuf {
    wbs_log::log_path().with_file_name("faders.json")
}

/// Writes the settings of the rack to faders.json. Why: the rack must come back the same after a restart.
pub(crate) fn save() {
    let v = {
        let r = lock(rack());
        json!({"channels": r.strips.iter().map(|s| json!({"flow": s.flow, "sens_db": s.sens_db, "filt": s.ins[0], "comp": s.ins[1], "ins": s.point, "level_db": s.level_db, "pan": s.pan, "push": s.push, "pull": s.pull, "on": s.on, "solo": s.solo, "m1": s.m1, "m2": s.m2,
            "subs": s.subs, "aux": s.aux.iter().map(|a| json!({"level_db": a.level_db, "pre": a.pre, "on": a.on})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
            "aux_masters": r.aux_masters.iter().map(|a| json!({"level_db": a.level_db, "on": a.on})).collect::<Vec<_>>(),
            "groups": r.groups.iter().map(|g| json!({"flow": g.flow, "filt": g.ins[0], "comp": g.ins[1], "ins": g.point, "level_db": g.level_db, "on": g.on, "m1": g.m1, "m2": g.m2,
                "aux": g.aux.iter().map(|a| json!({"level_db": a.level_db, "pre": a.pre, "on": a.on})).collect::<Vec<_>>()})).collect::<Vec<_>>()})
    };
    let f = file();
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Err(e) = std::fs::write(&f, serde_json::to_string_pretty(&v).unwrap_or_default()) {
        wbs_log::warn("faders", &format!("could not save {}: {e}", f.display()));
    }
}

/// Reads faders.json into the rack. Why: `start` gives back the saved rack.
pub(crate) fn restore() {
    let Ok(text) = std::fs::read_to_string(file()) else { return };
    let Ok(v) = serde_json::from_str::<Value>(&text) else { return };
    let mut r = lock(rack());
    load_into(&v, &mut r.strips);
    load_groups(&v, &mut r.groups);
    if let Some(a) = v.get("aux_masters").and_then(Value::as_array) {
        for (j, y) in a.iter().take(4).enumerate() {
            r.aux_masters[j] = AuxMaster { level_db: y.get("level_db").and_then(Value::as_f64).unwrap_or(0.0).clamp(AUX_RANGE[0], AUX_RANGE[1]), on: y.get("on").and_then(Value::as_bool).unwrap_or(true) };
        }
    }
}

/// Reads the saved sub-groups into `groups`. An older file has none. A file from before the inserts gives both
/// inserts in, as for a new group.
///
/// Why: `restore` and the tests load the groups with it.
pub(crate) fn load_groups(v: &Value, groups: &mut [Group]) {
    let Some(gs) = v.get("groups").and_then(Value::as_array) else { return };
    let f = |v: &Value, k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
    let b = |v: &Value, k: &str, d: bool| v.get(k).and_then(Value::as_bool).unwrap_or(d);
    for (k, x) in gs.iter().take(groups.len()).enumerate() {
        let g = &mut groups[k];
        g.flow = x.get("flow").and_then(Value::as_str).filter(|v| !own_out(v)).unwrap_or_default().to_string();
        g.ins = [b(x, "filt", true), b(x, "comp", true)];
        g.point = b(x, "ins", false);
        g.level_db = f(x, "level_db", 0.0).clamp(FADER_RANGE[0], FADER_RANGE[1]);
        g.on = b(x, "on", true);
        g.m1 = b(x, "m1", true);
        g.m2 = b(x, "m2", true);
        if let Some(a) = x.get("aux").and_then(Value::as_array) {
            for (j, y) in a.iter().take(4).enumerate() {
                g.aux[j] = Aux { level_db: f(y, "level_db", AUX_RANGE[0]).clamp(AUX_RANGE[0], AUX_RANGE[1]), pre: b(y, "pre", false), on: b(y, "on", true) };
            }
        }
    }
}

/// Reads the saved strips into `strips`. Older files have six subs, auxes without ON, and no EQ switch (then the EQ
/// is in, as for a new strip).
///
/// Why: `restore` and the tests load the strips with it.
pub(crate) fn load_into(v: &Value, strips: &mut [Strip]) {
    let Some(chs) = v.get("channels").and_then(Value::as_array) else { return };
    let f = |v: &Value, k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
    let b = |v: &Value, k: &str, d: bool| v.get(k).and_then(Value::as_bool).unwrap_or(d);
    for (k, x) in chs.iter().take(strips.len()).enumerate() {
        let s = &mut strips[k];
        s.flow = x.get("flow").and_then(Value::as_str).unwrap_or_default().to_string();
        s.sens_db = f(x, "sens_db", 0.0).clamp(SENS_RANGE[0], SENS_RANGE[1]);
        s.ins = [b(x, "filt", true), b(x, "comp", false)];
        s.point = b(x, "ins", false);
        s.level_db = f(x, "level_db", 0.0).clamp(FADER_RANGE[0], FADER_RANGE[1]);
        s.pan = f(x, "pan", 0.0).clamp(-1.0, 1.0);
        s.push = f(x, "push", 0.0).clamp(-1.0, 1.0);
        s.pull = f(x, "pull", 0.0).clamp(-1.0, 1.0);
        s.on = b(x, "on", true);
        s.solo = b(x, "solo", false);
        s.m1 = b(x, "m1", true);
        s.m2 = b(x, "m2", true);
        if let Some(a) = x.get("subs").and_then(Value::as_array) {
            // An older file has six. The others stay off.
            for (i, y) in a.iter().take(SUBS).enumerate() {
                s.subs[i] = y.as_bool().unwrap_or(false);
            }
        }
        if let Some(a) = x.get("aux").and_then(Value::as_array) {
            for (j, y) in a.iter().take(4).enumerate() {
                s.aux[j] = Aux { level_db: f(y, "level_db", AUX_RANGE[0]).clamp(AUX_RANGE[0], AUX_RANGE[1]), pre: b(y, "pre", false), on: b(y, "on", true) };
            }
        }
    }
}
