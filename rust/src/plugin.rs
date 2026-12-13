// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of the FADERS rack for the Tap host: the route /api/faders, the devices, the signal path of the flows
//! of the rack and the parameters.
//!
//! Why a separate file: the connection to the host is one job, apart from the rack (lib.rs). lib.rs re-exports `plug`.

use wbs_plugin::reply::loads_obj;
use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The FADERS plugin. Why: the host calls a `Plugin` for its routes and its devices.
struct FadersPlugin;

impl Plugin for FadersPlugin {
    wbs_plugin::endpoints!();
    fn name(&self) -> &'static str {
        "faders"
    }

    fn devices(&self) -> Vec<wbs_plugin::Device> {
        crate::devices()
    }

    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        match path {
            "/api/faders" => Some(Ok(json_reply(&crate::status()))),
            _ => None,
        }
    }

    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        match path {
            "/api/faders" => Some(loads_obj(body).and_then(|d| crate::post(&d)).map(|v| json_reply(&v))),
            _ => None,
        }
    }
}

/// Plugs the faders into the host: the route, the signal path, the parameters and the start.
///
/// Why: the host calls it once when the Tap starts.
pub fn plug() {
    wbs_plugin::register(&FadersPlugin);
    wbs_plugin::path::provide(hop);
    wbs_plugin::params::declare(params());
    // The rack receives and transmits when the MXL engine is up (3 s after the start).
    wbs_plugin::spawn_named("faders-start", || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        crate::start();
    });
}

/// Gives the signal path of a flow of the rack (wbs_plugin::path): an insert send, or one of the three transmitters
/// with each M470F that reaches the bus and its settings.
///
/// Why: the signal path view shows where the audio of a flow comes from.
fn hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    use wbs_plugin::path::Hop;
    let st = crate::status();
    // An insert send: the input of the strip (or the output of the EQ, into the COMPRESSOR), after SENSITIVITY.
    if let Some(rest) = flow.strip_prefix("wbs-faders-") {
        // An INSERT point send: the strip or group after its EQ and COMPRESSOR, out to the ROUTER.
        let (strip, group) = (rest.strip_prefix("ins-"), rest.strip_prefix("gins-"));
        if let Some((what, n, max)) = strip.map(|n| ("channels", n, crate::STRIPS)).or(group.map(|n| ("groups", n, crate::GROUPS))) {
            if let Some(n) = n.parse::<usize>().ok().filter(|n| (1..=max).contains(n)) {
                let c = &st[what][n - 1];
                let (name, back) = if what == "channels" { (format!("M470F CH {n}"), crate::ins_ret_flow(n - 1)) } else { (format!("M473 SUB-GROUP {n}"), crate::group_ins_ret_flow(n - 1)) };
                let mut h = Hop::new();
                if c["comp"].as_bool().unwrap_or(false) {
                    h = h.flow(c["comp_module"].as_str().map(crate::rack_out).unwrap_or_default());
                } else if c["filt"].as_bool().unwrap_or(false) {
                    h = h.flow(c["filt_module"].as_str().map(crate::rack_out).unwrap_or_default());
                } else if let Some(f) = c["flow"].as_str().filter(|f| !f.is_empty()) {
                    h = h.flow(f);
                }
                return Some(h.step(format!("{name}: INSERT send (after EQ and COMPRESSOR, before the fader), back from the ROUTER's {back}")));
            }
        }
        for (w, kind) in crate::INSERTS.iter().enumerate() {
            // A sub-group send: its folded stereo (or the output of the EQ, into the COMPRESSOR), before its level.
            if let Some(n) = rest.strip_prefix(&format!("g{kind}-")).and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=crate::GROUPS).contains(n)) {
                let g = &st["groups"][n - 1];
                let mut h = Hop::new();
                if w == 1 && g["filt"].as_bool().unwrap_or(false) {
                    h = h.flow(crate::rack_out(&crate::group_insert_module(n - 1, 0)));
                } else if let Some(f) = g["flow"].as_str().filter(|f| !f.is_empty()) {
                    h = h.flow(f);
                }
                return Some(h.step(format!("M473 SUB-GROUP {n}: SUB {n} (+ its input) folded to stereo, {} INSERT send to {}", crate::INSERT_NAME[w], crate::group_insert_module(n - 1, w))));
            }
            if let Some(n) = rest.strip_prefix(&format!("{kind}-")).and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=crate::STRIPS).contains(n)) {
                let c = &st["channels"][n - 1];
                let ins = [c["filt"].as_bool().unwrap_or(false), c["comp"].as_bool().unwrap_or(false)];
                let feed = crate::insert_feed(n - 1, c["flow"].as_str().unwrap_or(""), ins, w);
                let sens = c["sens_db"].as_f64().unwrap_or(0.0);
                let what = crate::INSERT_NAME[w];
                return Some(Hop::new().flow(feed).step(format!(
                    "M470F {} {n}: SENSITIVITY {sens:+.1} dB, {what} INSERT send to {}",
                    if c["stereo"].as_bool().unwrap_or(false) { "ST" } else { "CH" },
                    crate::insert_module(n - 1, w)
                )));
            }
        }
    }
    let bus = match flow {
        "wbs-faders-master" => "master",
        "wbs-faders-sub" => "sub",
        "wbs-faders-aux" => "aux",
        _ => return None,
    };
    let mut h = Hop::new();
    let mut strips = Vec::new();
    // SOLO in place: MASTER and SUB carry only the soloed strips (no change to AUX).
    let solo = bus != "aux" && st["channels"].as_array()?.iter().any(|c| c["solo"].as_bool().unwrap_or(false));
    for c in st["channels"].as_array()? {
        let f = c["flow"].as_str().unwrap_or("");
        if f.is_empty() || !c["on"].as_bool().unwrap_or(false) || (solo && !c["solo"].as_bool().unwrap_or(false)) {
            continue;
        }
        let n = c["ch"].as_u64().unwrap_or(0);
        let name = format!("M470F {} {n}", if c["stereo"].as_bool().unwrap_or(false) { "ST" } else { "CH" });
        let lvl = c["level_db"].as_f64().unwrap_or(0.0);
        let fader = if lvl <= crate::FADER_RANGE[0] { "fader OFF".to_string() } else { format!("fader {lvl:+.1} dB") };
        let pan = c["pan"].as_f64().unwrap_or(0.0);
        let pan = if pan.abs() < 0.01 { "pan centre".to_string() } else { format!("pan {}{:.0}%", if pan < 0.0 { "L" } else { "R" }, pan.abs() * 100.0) };
        let what = match bus {
            "master" => {
                let m: Vec<&str> = [("m1", "MASTER 1 (L)"), ("m2", "MASTER 2 (R)")].iter().filter(|(k, _)| c[*k].as_bool().unwrap_or(false)).map(|(_, t)| *t).collect();
                (!m.is_empty()).then(|| format!("{name}: {fader}, {pan}, CH ON, to {}", m.join(" and ")))
            }
            "sub" => {
                let s: Vec<String> = c["subs"].as_array()?.iter().enumerate().filter(|(_, v)| v.as_bool().unwrap_or(false)).map(|(k, _)| (k + 1).to_string()).collect();
                (!s.is_empty()).then(|| format!("{name}: {fader}, {pan}, CH ON, to SUB {}", s.join(", ")))
            }
            _ => {
                let a: Vec<String> = c["aux"].as_array()?.iter().enumerate()
                    .filter(|(_, a)| a["level_db"].as_f64().unwrap_or(-60.0) > -60.0)
                    .map(|(k, a)| format!("AUX {} {:+.1} dB {}", k + 1, a["level_db"].as_f64().unwrap_or(0.0), if a["pre"].as_bool().unwrap_or(false) { "pre fader" } else { "post fader" }))
                    .collect();
                (!a.is_empty()).then(|| format!("{name}: {fader}, CH ON, {}", a.join(", ")))
            }
        };
        if let Some(w) = what {
            // After its inserts, the signal comes back from the COMPRESSOR or EQ module (their own hops give the rest).
            let k = n as usize - 1;
            let ins = [c["filt"].as_bool().unwrap_or(false), c["comp"].as_bool().unwrap_or(false)];
            // The return of the INSERT point, while a signal comes back through the ROUTER.
            let back = c["ins"].as_bool().unwrap_or(false) && !c["ins_label"].as_str().unwrap_or("").is_empty();
            h = h.flow(if back { crate::ins_ret_flow(k) } else { crate::after_inserts(k, f, ins) });
            strips.push(w);
        }
    }
    let out = match bus {
        "master" => "FADERS MASTER (MASTER 1 L, MASTER 2 R)",
        "sub" => "FADERS SUB 1-8 (pairs 1/2, 3/4, 5/6, 7/8, the pan between them)",
        _ => "FADERS AUX 1-4",
    };
    if strips.is_empty() {
        return Some(h.step(format!("{out}: nothing assigned")));
    }
    Some(h.step(strips.join("; ")).step(format!("Summed onto {out}{}", if solo { " (SOLO: the soloed strips only)" } else { "" })))
}

/// Gives each parameter of the rack for the registry (wbs_plugin::params): each strip (faders/<n>/…), its AUX sends
/// (faders/<n>/aux/<k>/…), its SUB keys (faders/<n>/sub/<k>), the sub-groups (faders/group/<n>/…) and the AUX
/// masters (faders/aux/<k>/…).
///
/// Why: IS-07, IS-12, the API card and LOGIC read and set the rack through these parameters.
pub fn params() -> Vec<wbs_plugin::params::Param> {
    use wbs_plugin::params::Param;
    const M: &str = "faders";
    const A: &str = "/api/faders";
    let (f, x, s) = (crate::FADER_RANGE, crate::AUX_RANGE, crate::SENS_RANGE);
    let mut v = Vec::new();
    for n in 1..=crate::STRIPS {
        let (i, p, l) = (n - 1, format!("faders/{n}"), format!("FADERS {n}"));
        let ch = |key: &str| format!(r#"{{"ch": {n}, "{key}": $v}}"#);
        v.push(Param::number(M, format!("{p}/level"), format!("{l} · LEVEL"), f[0], f[1], "dB", 0.1).read(A, format!("/channels/{i}/level_db")).write(A, ch("level_db")).on_air());
        v.push(Param::boolean(M, format!("{p}/on"), format!("{l} · CH ON")).read(A, format!("/channels/{i}/on")).write(A, ch("on")).on_air());
        v.push(Param::boolean(M, format!("{p}/solo"), format!("{l} · SOLO")).read(A, format!("/channels/{i}/solo")).write(A, ch("solo")).on_air());
        v.push(Param::number(M, format!("{p}/pan"), format!("{l} · PAN"), -1.0, 1.0, "", 0.01).read(A, format!("/channels/{i}/pan")).write(A, ch("pan")));
        v.push(Param::number(M, format!("{p}/sens"), format!("{l} · SENSITIVITY"), s[0], s[1], "dB", 0.1).read(A, format!("/channels/{i}/sens_db")).write(A, ch("sens_db")));
        v.push(Param::boolean(M, format!("{p}/filt"), format!("{l} · EQ INSERT")).read(A, format!("/channels/{i}/filt")).write(A, ch("filt")));
        v.push(Param::boolean(M, format!("{p}/comp"), format!("{l} · COMPRESSOR INSERT")).read(A, format!("/channels/{i}/comp")).write(A, ch("comp")));
        v.push(Param::boolean(M, format!("{p}/ins"), format!("{l} · INSERT")).read(A, format!("/channels/{i}/ins")).write(A, ch("ins")));
        v.push(Param::boolean(M, format!("{p}/m1"), format!("{l} · MASTER 1")).read(A, format!("/channels/{i}/m1")).write(A, ch("m1")).on_air());
        v.push(Param::boolean(M, format!("{p}/m2"), format!("{l} · MASTER 2")).read(A, format!("/channels/{i}/m2")).write(A, ch("m2")).on_air());
        v.push(Param::text(M, format!("{p}/input"), format!("{l} · INPUT")).read(A, format!("/channels/{i}/flow")).write(A, ch("flow")).on_air());
        for k in 1..=crate::SUBS {
            v.push(Param::boolean(M, format!("{p}/sub/{k}"), format!("{l} · SUB {k}")).read(A, format!("/channels/{i}/subs/{}", k - 1)).write(A, format!(r#"{{"ch": {n}, "subs": {{"{k}": $v}}}}"#)));
        }
        for k in 1..=4 {
            let aux = |key: &str| format!(r#"{{"ch": {n}, "aux": {k}, "{key}": $v}}"#);
            let (ap, al, ar) = (format!("{p}/aux/{k}"), format!("{l} · AUX {k}"), format!("/channels/{i}/aux/{}", k - 1));
            v.push(Param::number(M, format!("{ap}/level"), format!("{al} · LEVEL"), x[0], x[1], "dB", 0.1).read(A, format!("{ar}/level_db")).write(A, aux("level_db")));
            v.push(Param::boolean(M, format!("{ap}/on"), format!("{al} · ON")).read(A, format!("{ar}/on")).write(A, aux("on")));
            v.push(Param::boolean(M, format!("{ap}/pre"), format!("{al} · PRE")).read(A, format!("{ar}/pre")).write(A, aux("pre")));
        }
    }
    for n in 1..=crate::SUBS {
        let (i, p, l) = (n - 1, format!("faders/group/{n}"), format!("M473 SUB {n}"));
        let g = |key: &str| format!(r#"{{"group": {n}, "{key}": $v}}"#);
        v.push(Param::number(M, format!("{p}/level"), format!("{l} · LEVEL"), f[0], f[1], "dB", 0.1).read(A, format!("/groups/{i}/level_db")).write(A, g("level_db")).on_air());
        v.push(Param::boolean(M, format!("{p}/on"), format!("{l} · ON")).read(A, format!("/groups/{i}/on")).write(A, g("on")).on_air());
        v.push(Param::boolean(M, format!("{p}/m1"), format!("{l} · MASTER 1")).read(A, format!("/groups/{i}/m1")).write(A, g("m1")).on_air());
        v.push(Param::boolean(M, format!("{p}/m2"), format!("{l} · MASTER 2")).read(A, format!("/groups/{i}/m2")).write(A, g("m2")).on_air());
        v.push(Param::boolean(M, format!("{p}/filt"), format!("{l} · EQ INSERT")).read(A, format!("/groups/{i}/filt")).write(A, g("filt")));
        v.push(Param::boolean(M, format!("{p}/comp"), format!("{l} · COMPRESSOR INSERT")).read(A, format!("/groups/{i}/comp")).write(A, g("comp")));
        v.push(Param::boolean(M, format!("{p}/ins"), format!("{l} · INSERT")).read(A, format!("/groups/{i}/ins")).write(A, g("ins")));
    }
    for k in 1..=4 {
        let (i, p, l) = (k - 1, format!("faders/aux/{k}"), format!("M479 AUX {k}"));
        let a = |key: &str| format!(r#"{{"aux_master": {k}, "{key}": $v}}"#);
        v.push(Param::number(M, format!("{p}/level"), format!("{l} · LEVEL"), x[0], x[1], "dB", 0.1).read(A, format!("/aux_masters/{i}/level_db")).write(A, a("level_db")).on_air());
        v.push(Param::boolean(M, format!("{p}/on"), format!("{l} · ON")).read(A, format!("/aux_masters/{i}/on")).write(A, a("on")).on_air());
    }
    v
}

#[cfg(test)]
mod tests {
    /// Each parameter reads a value from the status, and each write body is valid JSON.
    #[test]
    fn every_parameter_reads_a_value_and_its_body_parses() {
        let st = crate::status();
        let ps = super::params();
        assert!(ps.iter().any(|p| p.path == "faders/3/level"));
        for p in &ps {
            let (_, ptr) = p.get.as_ref().unwrap();
            assert!(st.pointer(ptr).is_some(), "{} reads nothing at {ptr}", p.path);
            let probe = match &p.kind {
                wbs_plugin::params::Kind::Text => serde_json::json!(""),
                _ => serde_json::json!(0),
            };
            p.body(&probe).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}
