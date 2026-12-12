// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The FADERS rack (the XTM's M470F modules): ten faders, the Penny & Giles fader of the AMS-81 with the M470A's
//! four AUX sends and the M470C's assigns (MASTER 1 / 2, SUB 1 … 8), onto the console's buses.
//!
//!   channels 1 … 48  mono: an MXL flow's first channel (user, 2026-12-09: "so i think we need to make 16 mono channels
//!                    and routers"; was 1-8 mono + ST 9-12): channel n is the placement's position n in the XTM.
//!                    25 … 48 are not placed (user, 2026-12-12: "channel 25-48 … not placed. just wild user specific
//!                    usages"), and a channel costs nothing until something is assigned to it ("it should grow ONLY if
//!                    there is something assigned"): its inserts are wired, their sends made and its DSP run only
//!                    while it has a flow
//!
//! Each strip: the fader (−16 = OFF … +15 dB, the AMS-81's range), PAN (constant power, −3 dB at the centre; on a
//! stereo strip the balance), CH ON, the assigns M1 (left) and M2 (right), SUB 1 … 8 (paired 1/2 … 7/8: odd the
//! left share, even the right share, after the fader), and AUX 1 … 4 (the strip summed to mono, stereo (L+R)/2, × the
//! send level −60 = OFF … +10 dB, its ON key (after the M520's; off = silent); PRE before the fader, still × CH
//! ON; else after it).
//!
//! Before all that, in this order: SENSITIVITY (the input trim, −20 … +20 dB), the EQ insert and the COMPRESSOR
//! insert, each with its own switch (`filt`, `comp`), hard-wired over MXL to the FILTERS and COMPRESSOR racks:
//!
//!   EQ           CH 1 … 8 → M462B.11 … M462B.18, CH 9 … 16 → M462A.11 … M462A.18, CH 17 … 24 → M462.11 … M462.18,
//!                then again for 25 … 48 at copies .51 … .58 (.31 … .38 are the sub-groups', .41 … .48 the INTERCOM's)
//!                (a bank of eight per rack, copy 11 / 51 + the strip's place in its bank)
//!   COMPRESSOR   CH 1 … 24 → M466, M466.2 … M466.24; CH 25 … 48 → M466.51 … M466.74
//!
//! An insert switched in sends the signal so far as its own flow (wbs-faders-filt-<n>, wbs-faders-comp-<n>; the
//! channel's width), points the module's source at it (POST /api/racks), and takes the channel on from the module's
//! output (wbs-rack-<id>). Switched out: the module's source is cleared only if it is still ours. A module whose
//! output is not running passes the dry signal, so a channel never goes silent.
//! The EQ is in from the start (a new strip, an older file without `filt`) and wired at start-up, so it is in the path
//! between the router and the fader (user, 2026-12-10); the module's own IN key is its bypass. The COMPRESSOR starts out
//! (M466 … M466.4 are the COMPRESSOR rack's too).
//!
//! Then the INSERT point (user, 2026-12-10: "each M470A needs this patchable thing as well"), still before the fader:
//! EQ → COMPRESSOR → INSERT → fader. Switched in (`ins`), the signal so far goes out on wbs-faders-ins-<n> (the
//! strip's width; "M470F CH n INSERT SEND") and comes back from the ROUTER's insert return for the channel,
//! wbs-router-ins-ch-<n> (INS CH n, a destination in the INPUTS router: "if it's routed there to that input in the
//! input section, this is the way"; its first channel). Nothing routed there: no return flow, the send only, the signal
//! dry. Out: no send.
//!
//! SOLO (the M470A's): solo in place. While any strip is soloed, MASTER and SUB carry only the soloed strips; the
//! AUX sends are untouched (pre and post as ever).
//!
//! Three transmitters: wbs-faders-master (2 ch, "FADERS MASTER"), wbs-faders-sub (8 ch, "FADERS SUB 1-8"),
//! wbs-faders-aux (4 ch, "FADERS AUX 1-4"). Gains move on a 10 ms ramp, so a fader moved is never a click.
//! And each SUB and AUX its own summing output, made while something is routed to it (user, 2026-12-06: "these all
//! need to go to a summing out", "all the S1- and Auxes should be created dynamically"): wbs-faders-s<n> ("FADERS
//! SUB n", 1 ch) while a strip's SUB n key is in, wbs-faders-a<n> ("FADERS AUX n") while a strip sends to AUX n
//! (its ON in, its level above off); closed when the last one lets go. Listed in GET as `outs`.
//!
//! GET  /api/faders   {channels: [{ch, stereo, flow, label, sens_db, filt, comp, filt_module, comp_module,
//!                    ins, ins_send, ins_ret, ins_label (the return's label, "" while nothing comes back), level_db, pan, on, solo, m1, m2, subs: [8], aux: [{level_db,
//!                    pre, on}] ×4, dbfs}] ×48, groups,  buses: {master|sub|aux: {flow, dbfs}},
//!                    outs: [{flow, label, bus: "sub"|"aux", n}] (the summing outputs made now), error}
//! POST /api/faders   {ch: 1…48, flow?, sens_db?, filt?, comp?, ins?, level_db?, pan?, push?, pull?, on?, solo?, m1?, m2?,
//!                    subs?: [bool ×8] | {"n": bool}}
//!                    {ch: 1…48, aux: 1…4, level_db?, pre?, on?}
//! THE SUB-GROUPS (M473, the SUMMING tab; user, 2026-12-09: "this is a sub group module summing point", "busses can
//! be however big into a sub group", "it can route to the masters and auxes"): eight summing points. M473 n takes the console's
//! SUB n directly, inside the rack's own mix (user, 2026-12-09: "the M473 should be getting their inputs from the
//! console busses", "as direct as possible": never out to a flow and back); a flow of any width can be summed in
//! beside it (the placement's 2.0 / 4.0 / 5.1 mix, a PRE-MIX bus …; never the rack's own outputs), its LEVEL (the fader's range) and ON,
//! M1 / M2 onto the masters (folded to stereo: mono to both, 4.0 and 5.1 by the ITU fold, more by odd / even), and
//! AUX 1 … 4 (its mono sum, PRE / POST, ON) as a strip's.
//!
//! Each sub-group has the strips' two inserts, EQ then COMPRESSOR (`filt`, `comp`), on its folded stereo, before its
//! LEVEL / ON go onto the masters and auxes: SUB-GROUP 1 … 8 → EQ M462B.31 … M462B.38, COMPRESSOR M466.31 … M466.38,
//! sent as 2-channel flows wbs-faders-gfilt-<n>, wbs-faders-gcomp-<n> ("M473 SUB-GROUP n EQ SEND"), wired and dry
//! as a strip's. Both in from the start (their modules are the groups' own) and wired at start-up. Then the group's
//! INSERT point (user, 2026-12-10: "the sub groups need an insert point", "and that should be compression pre fader"),
//! as a strip's: EQ → COMPRESSOR → INSERT → level; send wbs-faders-gins-<n> (2 ch, "M473 SUB-GROUP n INSERT SEND"),
//! return the ROUTER's INS SG n, wbs-router-ins-sg-<n> (1 ch to both sides, more: the first two).
//!
//! GET  /api/faders   … groups: [{group, flow, label, channels, filt, comp, filt_module, comp_module, ins, ins_send,
//!                    ins_ret, ins_label, level_db, on, m1, m2, aux: [{level_db, pre, on}] ×4, dbfs: [channels]}] ×8
//! POST /api/faders   {group: 1…8, flow?, filt?, comp?, ins?, level_db?, on?, m1?, m2?}
//! (`ins_ret` is fixed: patched in the ROUTER, POST /api/router {ins_ch | ins_sg: n, inputs: [flow]}.)
//!                    {group: 1…8, aux: 1…4, level_db?, pre?, on?}
//! THE AUX MASTERS (M479; user, 2026-12-09: "aux 1234 need an M479 aux summing module"): AUX 1 … 4 each a LEVEL
//! (−60 off … +10 dB) and ON, after the sum, before the transmitters (wbs-faders-aux, wbs-faders-a<n>).
//!
//! GET  /api/faders   … aux_masters: [{level_db, on}] ×4
//! POST /api/faders   {aux_master: 1…4, level_db?, on?}
//! The INTERCOM talks into AUX n through its matrix (COMS wbs-coms-aux<n>), summed in before the AUX's M479.
//! Kept in faders.json beside the log.

mod plugin;
pub use plugin::plug;

use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::{lock, peaks, Reader, MAX_BLOCK, MAX_CHANNELS, RING_S};

/// the console's channels: 1 … 24 the placement's, 25 … 48 the user's own (not placed)
pub const STRIPS: usize = 48;
/// the channels a placement fills
pub const PLACED: usize = 24;
/// every channel mono (the stereo ST 9 … 12 gone, 2026-12-09); kept so a stereo strip could come back
pub fn stereo(_k: usize) -> bool {
    false
}
/// 0 at the top, attenuation to ∞ (off) at the bottom, as the P&G fader is printed (user, 2026-12-07: "0 at the top")
pub const FADER_RANGE: [f64; 2] = [-80.0, 0.0];
pub const AUX_RANGE: [f64; 2] = [-60.0, 10.0];
pub const SENS_RANGE: [f64; 2] = [-20.0, 20.0];
/// the two inserts, in the order the signal meets them
pub const INSERTS: [&str; 2] = ["filt", "comp"];
/// their names, then the INSERT point's (slot 2 of the sends and returns)
const INSERT_NAME: [&str; 3] = ["EQ", "COMPRESSOR", "INSERT"];
/// the sends and returns each strip and group has: EQ, COMPRESSOR, the INSERT point
const W: usize = 3;

/// SENSITIVITY, the input trim
pub fn sens_gain(db: f64) -> f64 {
    10f64.powf(db.clamp(SENS_RANGE[0], SENS_RANGE[1]) / 20.0)
}
/// The rack module strip `k` (0-based) is wired to for insert `which` (0 EQ, 1 COMPRESSOR). The EQ by bank of
/// eight (user, 2026-12-10): CH 1-8 the M462Bs, 9-16 the M462As, 17-24 the M462s, copies .11 … .18; CH 25-48 the
/// same three again at copies .51 … .58. The COMPRESSOR: CH n → M466.n, CH 25-48 → M466.51 … M466.74.
pub fn insert_module(k: usize, which: usize) -> String {
    let (k, hi) = (k % PLACED, k >= PLACED);
    if which == 0 {
        let model = ["M462B", "M462A", "M462"][(k / 8).min(2)];
        format!("{model}.{}", if hi { 51 } else { 11 } + k % 8)
    } else if hi {
        format!("M466.{}", 51 + k)
    } else if k == 0 {
        "M466".to_string()
    } else {
        format!("M466.{}", k + 1)
    }
}
/// The rack module sub-group `g` (0-based) is wired to for insert `which`: M462B.31 … .38, M466.31 … .38.
pub fn group_insert_module(g: usize, which: usize) -> String {
    format!("{}.{}", if which == 0 { "M462B" } else { "M466" }, 31 + g)
}
/// The INSERT point's send of strip `k` / sub-group `g`, and its return (the ROUTER's insert-return destination).
pub fn ins_send_flow(k: usize) -> String {
    format!("wbs-faders-ins-{}", k + 1)
}
pub fn group_ins_send_flow(g: usize) -> String {
    format!("wbs-faders-gins-{}", g + 1)
}
pub fn ins_ret_flow(k: usize) -> String {
    format!("wbs-router-ins-ch-{}", k + 1)
}
pub fn group_ins_ret_flow(g: usize) -> String {
    format!("wbs-router-ins-sg-{}", g + 1)
}
/// The flow sub-group `g` sends to its insert `which` (2 ch).
pub fn group_send_flow(g: usize, which: usize) -> String {
    format!("wbs-faders-g{}-{}", INSERTS[which], g + 1)
}
/// A rack module's output flow (as apps/racks names it).
pub fn rack_out(id: &str) -> String {
    format!("wbs-rack-{}", id.to_ascii_lowercase().replace('.', "-"))
}
/// The flow strip `k` sends to its insert `which`.
pub fn send_flow(k: usize, which: usize) -> String {
    format!("wbs-faders-{}-{}", INSERTS[which], k + 1)
}
/// The flow the signal of strip `k` comes out of after its inserts (`flow`: its input).
pub fn after_inserts(k: usize, flow: &str, ins: [bool; 2]) -> String {
    match (ins[0], ins[1]) {
        (_, true) => rack_out(&insert_module(k, 1)),
        (true, false) => rack_out(&insert_module(k, 0)),
        _ => flow.to_string(),
    }
}
/// What insert `which` of strip `k` is fed from: the input, or the FILTER's output when both are in.
pub fn insert_feed(k: usize, flow: &str, ins: [bool; 2], which: usize) -> String {
    if which == 1 && ins[0] { rack_out(&insert_module(k, 0)) } else { flow.to_string() }
}
const RATE: u32 = 48000;
const RAMP_S: f64 = 0.01;
/// the three transmitters: id, label, channels
pub const OUTS: [(&str, &str, usize); 3] =
    [("wbs-faders-master", "FADERS MASTER", 2), ("wbs-faders-sub", "FADERS SUB 1-8", 8), ("wbs-faders-aux", "FADERS AUX 1-4", 4)];
/// the subs
pub const SUBS: usize = 8;
/// the summing outputs made on demand: SUB 1 … 8, then AUX 1 … 4
const DYN: usize = SUBS + 4;
/// summing output `j`: (flow id, label)
fn dyn_out(j: usize) -> (String, String) {
    if j < SUBS { (format!("wbs-faders-s{}", j + 1), format!("FADERS SUB {}", j + 1)) } else { (format!("wbs-faders-a{}", j - SUBS + 1), format!("FADERS AUX {}", j - SUBS + 1)) }
}
/// Which summing outputs something is routed to now.
fn dyn_wanted(strips: &[Strip], groups: &[Group]) -> [bool; DYN] {
    let mut w = [false; DYN];
    for g in groups {
        for (a, x) in g.aux.iter().enumerate() {
            w[SUBS + a] |= x.on && x.level_db > AUX_RANGE[0];
        }
    }
    for s in strips {
        for (k, on) in s.subs.iter().enumerate() {
            w[k] |= *on;
        }
        for (a, x) in s.aux.iter().enumerate() {
            w[SUBS + a] |= x.on && x.level_db > AUX_RANGE[0];
        }
    }
    w
}
/// the coefficients a strip has: master L, R, sub 1 … 8, aux 1 … 4
const NC: usize = 2 + SUBS + 4;
const AUX0: usize = 2 + SUBS;

/// The fader: its bottom (−16) is off.
pub fn fader_gain(db: f64) -> f64 {
    if db <= FADER_RANGE[0] { 0.0 } else { 10f64.powf(db.min(FADER_RANGE[1]) / 20.0) }
}
/// An AUX send: its bottom (−60) is off.
pub fn aux_gain(db: f64) -> f64 {
    if db <= AUX_RANGE[0] { 0.0 } else { 10f64.powf(db.min(AUX_RANGE[1]) / 20.0) }
}
/// Constant-power pan: (left, right), −3 dB each at the centre.
pub fn pan_law(pan: f64) -> (f64, f64) {
    let t = (pan.clamp(-1.0, 1.0) + 1.0) * std::f64::consts::FRAC_PI_4;
    (t.cos(), t.sin())
}

#[derive(Clone, Copy)]
pub struct Aux {
    pub level_db: f64,
    pub pre: bool,
    pub on: bool,
}

#[derive(Clone)]
pub struct Strip {
    pub flow: String,
    pub label: String,
    pub sens_db: f64,
    /// FILTER, COMPRESSOR switched in
    pub ins: [bool; 2],
    /// the INSERT point in (after the COMPRESSOR, before the fader)
    pub point: bool,
    /// the return's label while it comes back ("" else)
    pub ins_label: String,
    pub level_db: f64,
    pub pan: f64,
    /// PUSH, depth: −1 closer … +1 away; PULL, height: −1 pull down … +1 pull up (user, 2026-12-09: "we need push that is
    /// depth far and near", "PAN PUSH and not lift PULL", "pull up and pull down", "closer and away"); carried for the
    /// placement and an immersive mix, no gain here
    pub push: f64,
    pub pull: f64,
    pub on: bool,
    pub solo: bool,
    pub m1: bool,
    pub m2: bool,
    pub subs: [bool; SUBS],
    pub aux: [Aux; 4],
    peak: Vec<f32>,
    g: [f64; NC],
    /// SENSITIVITY's gain now (ramped)
    gs: f64,
}

impl Strip {
    pub fn new() -> Strip {
        Strip {
            flow: String::new(),
            label: String::new(),
            sens_db: 0.0,
            // the EQ in from the start, between the router and the fader (user, 2026-12-10: "the EQs are inserted
            // between the router and the fader"; the module's own IN key is the bypass); the COMPRESSOR out (M466 …
            // M466.4 are the COMPRESSOR rack's too)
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
            aux: [Aux { level_db: AUX_RANGE[0], pre: false, on: true }; 4],
            peak: Vec::new(),
            g: [0.0; NC],
            gs: 1.0,
        }
    }
    /// the fader × CH ON
    pub fn post(&self) -> f64 {
        if self.on { fader_gain(self.level_db) } else { 0.0 }
    }
    /// What each bus gets with nothing soloed.
    pub fn coefs(&self) -> [f64; NC] {
        self.coefs_with(false)
    }
    /// What each bus gets: [0, 1] master L / R off the left / right shares, [2 … 9] sub 1 … 8, [10 … 13] aux 1 … 4
    /// (off the mono sum). `any_solo`: some strip is soloed, so a strip that is not is muted on MASTER and SUB
    /// (solo in place); its AUX sends stay.
    pub fn coefs_with(&self, any_solo: bool) -> [f64; NC] {
        let f = self.post();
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
            c[AUX0 + j] = if a.on { aux_gain(a.level_db) * at } else { 0.0 };
        }
        c
    }
}

/// The sub-groups (M473): eight summing points.
pub const GROUPS: usize = 8;

#[derive(Clone)]
pub struct Group {
    pub flow: String,
    pub label: String,
    /// the channels of the flow as opened (0: not open)
    pub channels: usize,
    /// EQ, COMPRESSOR switched in (on the folded stereo); both in from the start (their modules are the groups' own)
    pub ins: [bool; 2],
    /// the INSERT point in (after the COMPRESSOR, before the level), and its return's label
    pub point: bool,
    pub ins_label: String,
    pub level_db: f64,
    pub on: bool,
    pub m1: bool,
    pub m2: bool,
    pub aux: [Aux; 4],
    peak: Vec<f32>,
    g: [f64; NC],
}

impl Group {
    pub fn new() -> Group {
        Group { flow: String::new(), label: String::new(), channels: 0, ins: [true; 2], point: false, ins_label: String::new(), level_db: 0.0, on: true, m1: true, m2: true,
            aux: [Aux { level_db: AUX_RANGE[0], pre: false, on: true }; 4], peak: Vec::new(), g: [0.0; NC] }
    }
    pub fn post(&self) -> f64 {
        if self.on { fader_gain(self.level_db) } else { 0.0 }
    }
    /// What each bus gets: the masters off the fold's left / right at the level (no pan), the auxes off its mono sum.
    pub fn coefs(&self) -> [f64; NC] {
        let f = self.post();
        let mut c = [0.0; NC];
        c[0] = if self.m1 { f } else { 0.0 };
        c[1] = if self.m2 { f } else { 0.0 };
        for (j, a) in self.aux.iter().enumerate() {
            let at = if a.pre { if self.on { 1.0 } else { 0.0 } } else { f };
            c[AUX0 + j] = if a.on { aux_gain(a.level_db) * at } else { 0.0 };
        }
        c
    }
}

impl Default for Group {
    fn default() -> Group {
        Group::new()
    }
}

/// A bus of any width folded to stereo (left, right): mono to both, stereo as it is, 4.0 (L R Ls Rs) and 5.1
/// (L R C LFE Ls Rs) by the ITU fold (centre and surrounds at −3 dB, no LFE), anything else odd channels left, even
/// right, at 1/√(n/2).
pub fn fold(b: &[Vec<f64>], n: usize) -> (Vec<f64>, Vec<f64>) {
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let at = |k: usize, i: usize| b.get(k).and_then(|x| x.get(i)).copied().unwrap_or(0.0);
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        let (x, y) = match b.len() {
            0 => (0.0, 0.0),
            1 => (at(0, i), at(0, i)),
            2 | 3 => (at(0, i), at(1, i)),
            4 | 5 => (at(0, i) + c * at(2, i), at(1, i) + c * at(3, i)),
            6 => (at(0, i) + c * at(2, i) + c * at(4, i), at(1, i) + c * at(2, i) + c * at(5, i)),
            w => {
                let g = 1.0 / ((w as f64) / 2.0).sqrt();
                let (mut x, mut y) = (0.0, 0.0);
                for k in 0..w {
                    if k % 2 == 0 { x += at(k, i) } else { y += at(k, i) }
                }
                (x * g, y * g)
            }
        };
        l[i] = x;
        r[i] = y;
    }
    (l, r)
}

impl Default for Strip {
    fn default() -> Strip {
        Strip::new()
    }
}

/// Add one strip's block (left, right; the same for mono) into the buses (master 2, sub 8, aux 4) with per-sample
/// coefficients `c[i][k]` (sample i, coefficient k).
pub fn apply(l: &[f64], r: &[f64], c: &[[f64; NC]], buses: &mut [Vec<Vec<f64>>; 3]) {
    for (i, (x, y)) in l.iter().zip(r).enumerate() {
        let k = &c[i];
        buses[0][0][i] += x * k[0];
        buses[0][1][i] += y * k[1];
        for s in 0..SUBS {
            buses[1][s][i] += (if s % 2 == 0 { x } else { y }) * k[2 + s];
        }
        let m = (x + y) * 0.5;
        for a in 0..4 {
            buses[2][a][i] += m * k[AUX0 + a];
        }
    }
}

/// an AUX master (M479): its level and ON
#[derive(Clone, Copy)]
pub struct AuxMaster {
    pub level_db: f64,
    pub on: bool,
}
impl AuxMaster {
    pub fn gain(&self) -> f64 {
        if self.on { aux_gain(self.level_db) } else { 0.0 }
    }
}
const AUX_MASTER0: AuxMaster = AuxMaster { level_db: 0.0, on: true };

struct Rack {
    aux_masters: [AuxMaster; 4],
    /// the AUX masters' gains now (ramped)
    aux_g: [f64; 4],
    strips: Vec<Strip>,
    groups: Vec<Group>,
    bus_peak: [Vec<f32>; 3],
    outs: [Option<Arc<MxlFlow>>; 3],
    /// the summing outputs made on demand (SUB 1 … 8, AUX 1 … 4)
    dyn_outs: [Option<Arc<MxlFlow>>; DYN],
    /// each strip's insert sends (EQ, COMPRESSOR), then each sub-group's (at STRIPS + g)
    sends: Vec<[Option<Arc<MxlFlow>>; W]>,
    error: String,
}

fn rack() -> &'static Mutex<Rack> {
    static S: OnceLock<Mutex<Rack>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Rack { aux_masters: [AUX_MASTER0; 4], aux_g: [1.0; 4], strips: (0..STRIPS).map(|_| Strip::new()).collect(), groups: (0..GROUPS).map(|_| Group::new()).collect(), bus_peak: Default::default(), outs: Default::default(), dyn_outs: Default::default(), sends: (0..STRIPS + GROUPS).map(|_| Default::default()).collect(), error: String::new() }))
}

static REV: AtomicU64 = AtomicU64::new(0);

fn db(v: &[f32]) -> Vec<f64> {
    v.iter().map(|p| if *p > 1e-6 { (20.0 * p.log10() as f64 * 10.0).round() / 10.0 } else { -120.0 }).collect()
}

pub fn status() -> Value {
    let r = lock(rack());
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
    let aux_masters: Vec<Value> = r.aux_masters.iter().map(|a| json!({"level_db": a.level_db, "on": a.on})).collect();
    json!({"channels": channels, "groups": groups, "aux_masters": aux_masters, "buses": {"master": bus(0), "sub": bus(1), "aux": bus(2)}, "outs": outs, "error": r.error})
}

/// The devices the rack made (GET /api/plugins): the 48 M470F channels, the eight M473 sub-groups, then the buses:
/// MASTER, SUB 1 … 8, AUX 1 … 4 (with its M479). Cheap: the rack under its lock.
pub fn devices() -> Vec<wbs_plugin::Device> {
    devices_of(&lock(rack()))
}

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
    v
}

fn num(d: &Map<String, Value>, k: &str, r: [f64; 2]) -> Result<Option<f64>, String> {
    match d.get(k) {
        None => Ok(None),
        Some(v) => v.as_f64().map(|x| Some(x.clamp(r[0], r[1]))).ok_or_else(|| format!("{k} must be a number ({} … {})", r[0], r[1])),
    }
}

/// The rack's own outputs: no sub-group or strip may take them (a loop; SUB n reaches M473 n directly, never over a flow).
/// The insert sends too (wbs-faders-filt-<n>, -comp-<n>, -ins-<n>, -gfilt-<n>, -gcomp-<n>, -gins-<n>).
fn own_out(v: &str) -> bool {
    OUTS.iter().any(|o| o.0 == v)
        || (0..DYN).any(|j| dyn_out(j).0 == v)
        || (0..STRIPS).any(|k| (0..W).any(|w| Slot::Strip(k).send(w) == v))
        || (0..GROUPS).any(|g| (0..W).any(|w| Slot::Group(g).send(w) == v))
}

fn post_group(d: &Map<String, Value>) -> Result<Value, String> {
    let k = d.get("group").and_then(Value::as_u64).filter(|n| (1..=GROUPS as u64).contains(n)).ok_or("group must be 1 … 8")? as usize - 1;
    let flow = match d.get("flow") {
        None => None,
        Some(v) => {
            let v = v.as_str().ok_or("flow must be a flow id or \"\"")?.trim().to_string();
            if own_out(&v) {
                return Err(format!("sub-group {} cannot take the rack's own master or aux {v}", k + 1));
            }
            Some(v)
        }
    };
    let mut switched = Vec::new();
    {
        let mut r = lock(rack());
        let g = &mut r.groups[k];
        if let Some(a) = d.get("aux") {
            let j = a.as_u64().filter(|n| (1..=4).contains(n)).ok_or("aux must be 1 … 4")? as usize - 1;
            let lvl = num(d, "level_db", AUX_RANGE)?;
            let x = &mut g.aux[j];
            if let Some(l) = lvl {
                x.level_db = l;
            }
            if let Some(p) = d.get("pre") {
                x.pre = wbs_pyshim::truthy(p);
            }
            if let Some(o) = d.get("on") {
                x.on = wbs_pyshim::truthy(o);
            }
        } else {
            if let Some(l) = num(d, "level_db", FADER_RANGE)? {
                g.level_db = l;
            }
            for (key, b) in [("on", &mut g.on), ("m1", &mut g.m1), ("m2", &mut g.m2)] {
                if let Some(v) = d.get(key) {
                    *b = wbs_pyshim::truthy(v);
                }
            }
            for (w, key) in INSERTS.iter().enumerate() {
                if let Some(v) = d.get(*key) {
                    let on = wbs_pyshim::truthy(v);
                    if g.ins[w] != on {
                        g.ins[w] = on;
                        switched.push((w, on));
                    }
                }
            }
            if let Some(v) = d.get("ins") {
                let on = wbs_pyshim::truthy(v);
                if g.point != on {
                    g.point = on;
                    g.ins_label.clear();
                    switched.push((2, on));
                }
            }
            if let Some(f) = flow {
                if g.flow != f {
                    g.flow = f;
                    g.label.clear();
                    g.channels = 0;
                    g.peak.clear();
                    REV.fetch_add(1, Ordering::AcqRel);
                }
            }
        }
    }
    if !switched.is_empty() {
        REV.fetch_add(1, Ordering::AcqRel);
    }
    for (w, on) in switched {
        link(Slot::Group(k), w, on);
    }
    save();
    Ok(status())
}

pub fn post(d: &Map<String, Value>) -> Result<Value, String> {
    if d.contains_key("group") {
        return post_group(d);
    }
    if let Some(a) = d.get("aux_master") {
        let j = a.as_u64().filter(|n| (1..=4).contains(n)).ok_or("aux_master must be 1 … 4")? as usize - 1;
        let lvl = num(d, "level_db", AUX_RANGE)?;
        {
            let mut r = lock(rack());
            let m = &mut r.aux_masters[j];
            if let Some(l) = lvl {
                m.level_db = l;
            }
            if let Some(o) = d.get("on") {
                m.on = wbs_pyshim::truthy(o);
            }
        }
        save();
        return Ok(status());
    }
    let k = d.get("ch").and_then(Value::as_u64).filter(|n| (1..=STRIPS as u64).contains(n)).ok_or(format!("ch must be 1 … {STRIPS}"))? as usize - 1;
    let flow = match d.get("flow") {
        None => None,
        Some(v) => {
            let v = v.as_str().ok_or("flow must be a flow id or \"\"")?.trim().to_string();
            if own_out(&v) {
                return Err(format!("channel {} cannot take the rack's own output {v}", k + 1));
            }
            Some(v)
        }
    };
    if let Some(a) = d.get("aux") {
        let j = a.as_u64().filter(|n| (1..=4).contains(n)).ok_or("aux must be 1 … 4")? as usize - 1;
        let lvl = num(d, "level_db", AUX_RANGE)?;
        let mut r = lock(rack());
        let x = &mut r.strips[k].aux[j];
        if let Some(l) = lvl {
            x.level_db = l;
        }
        if let Some(p) = d.get("pre") {
            x.pre = wbs_pyshim::truthy(p);
        }
        if let Some(o) = d.get("on") {
            x.on = wbs_pyshim::truthy(o);
        }
    } else {
        let lvl = num(d, "level_db", FADER_RANGE)?;
        let pan = num(d, "pan", [-1.0, 1.0])?;
        let push = num(d, "push", [-1.0, 1.0])?;
        let pull = num(d, "pull", [-1.0, 1.0])?;
        let sens = num(d, "sens_db", SENS_RANGE)?;
        let ins: [Option<bool>; W] = std::array::from_fn(|w| d.get(if w < 2 { INSERTS[w] } else { "ins" }).map(wbs_pyshim::truthy));
        let subs = match d.get("subs") {
            None => None,
            Some(v) => {
                let mut s = lock(rack()).strips[k].subs;
                // [bool ×8], or {"n": bool} for SUB n alone (the parameter registry sets one key at a time)
                if let Some(o) = v.as_object() {
                    for (n, b) in o {
                        let i = n.parse::<usize>().ok().filter(|n| (1..=SUBS).contains(n)).ok_or("subs {n: bool}: n is 1 … 8")?;
                        s[i - 1] = wbs_pyshim::truthy(b);
                    }
                } else {
                    let a = v.as_array().ok_or("subs must be [bool ×8] or {n: bool}")?;
                    for (i, b) in a.iter().take(SUBS).enumerate() {
                        s[i] = wbs_pyshim::truthy(b);
                    }
                }
                Some(s)
            }
        };
        let mut r = lock(rack());
        let was: [bool; W] = std::array::from_fn(|w| Slot::Strip(k).wired(&r, w));
        let s = &mut r.strips[k];
        if let Some(f) = flow {
            if s.flow != f {
                s.flow = f;
                s.label.clear();
                s.peak.clear();
                REV.fetch_add(1, Ordering::AcqRel);
            }
        }
        if let Some(l) = lvl {
            s.level_db = l;
        }
        if let Some(x) = sens {
            s.sens_db = x;
        }
        let mut switched = Vec::new();
        for (w, v) in ins.iter().enumerate() {
            if let Some(on) = *v {
                let cur = if w < 2 { &mut s.ins[w] } else { &mut s.point };
                if *cur != on {
                    *cur = on;
                    switched.push((w, on));
                }
            }
        }
        if ins[2] == Some(false) {
            s.ins_label.clear();
        }
        if !switched.is_empty() {
            REV.fetch_add(1, Ordering::AcqRel);
        }
        if let Some(p) = pan {
            s.pan = p;
        }
        if let Some(p) = push {
            s.push = p;
        }
        if let Some(p) = pull {
            s.pull = p;
        }
        for (key, b) in [("on", &mut s.on), ("solo", &mut s.solo), ("m1", &mut s.m1), ("m2", &mut s.m2)] {
            if let Some(v) = d.get(key) {
                *b = wbs_pyshim::truthy(v);
            }
        }
        if let Some(x) = subs {
            s.subs = x;
        }
        // wired or let go as the switch or the assignment changed: a channel given a flow takes its inserts, one left
        // with none gives them back
        let now: [bool; W] = std::array::from_fn(|w| Slot::Strip(k).wired(&r, w));
        drop(r);
        for w in (0..W).filter(|&w| was[w] != now[w]) {
            link(Slot::Strip(k), w, now[w]);
        }
    }
    save();
    Ok(status())
}

// ── the inserts: the racks over their own API (apps talk through the host, never each other's crates) ──────────────

fn rack_post(v: Value) {
    match wbs_plugin::route_post("/api/racks", &v.to_string()) {
        Some(Ok(_)) => {}
        Some(Err(e)) => wbs_log::warn("faders", &format!("racks: {e}")),
        None => wbs_log::warn("faders", "racks: no /api/racks in this TAP"),
    }
}

/// The source a rack module has now (None: no such module running).
fn rack_source(id: &str) -> Option<String> {
    let Some(Ok(wbs_plugin::reply::Reply::Json(_, body))) = wbs_plugin::route_get("/api/racks", "") else { return None };
    let v: Value = serde_json::from_slice(&body).ok()?;
    v.pointer(&format!("/racks/{}/source", id.replace('~', "~0").replace('/', "~1"))).and_then(Value::as_str).map(str::to_string)
}

/// What an insert belongs to: strip k, or sub-group g (both 0-based).
#[derive(Clone, Copy)]
enum Slot {
    Strip(usize),
    Group(usize),
}

impl Slot {
    fn module(self, w: usize) -> String {
        match self {
            Slot::Strip(k) => insert_module(k, w),
            Slot::Group(g) => group_insert_module(g, w),
        }
    }
    fn send(self, w: usize) -> String {
        match (self, w) {
            (Slot::Strip(k), 2) => ins_send_flow(k),
            (Slot::Group(g), 2) => group_ins_send_flow(g),
            (Slot::Strip(k), _) => send_flow(k, w),
            (Slot::Group(g), _) => group_send_flow(g, w),
        }
    }
    /// what comes back: the rack module's output, or the INSERT point's router return
    fn ret(self, w: usize) -> String {
        match (self, w) {
            (Slot::Strip(k), 2) => ins_ret_flow(k),
            (Slot::Group(g), 2) => group_ins_ret_flow(g),
            _ => rack_out(&self.module(w)),
        }
    }
    /// switched in now
    fn on(self, r: &Rack, w: usize) -> bool {
        match self {
            Slot::Strip(k) => if w < 2 { r.strips[k].ins[w] } else { r.strips[k].point },
            Slot::Group(g) => if w < 2 { r.groups[g].ins[w] } else { r.groups[g].point },
        }
    }
    /// wired now: switched in, and (a channel) something assigned to it; a channel with no flow keeps its switches but
    /// holds no send, no module and no return (user, 2026-12-12: "it should grow ONLY if there is something assigned")
    fn wired(self, r: &Rack, w: usize) -> bool {
        self.on(r, w) && match self {
            Slot::Strip(k) => !r.strips[k].flow.is_empty(),
            Slot::Group(_) => true,
        }
    }
    /// its place in Rack::sends (and the worker's rets / 2)
    fn index(self) -> usize {
        match self {
            Slot::Strip(k) => k,
            Slot::Group(g) => STRIPS + g,
        }
    }
    fn of(i: usize) -> Slot {
        if i < STRIPS { Slot::Strip(i) } else { Slot::Group(i - STRIPS) }
    }
    fn name(self) -> String {
        match self {
            Slot::Strip(k) => format!("CH {}", k + 1),
            Slot::Group(g) => format!("SUB-GROUP {}", g + 1),
        }
    }
    /// the send's width: the strip's, a sub-group's folded stereo
    fn channels(self) -> usize {
        match self {
            Slot::Strip(k) => if stereo(k) { 2 } else { 1 },
            Slot::Group(_) => 2,
        }
    }
    fn label(self, w: usize) -> String {
        match self {
            Slot::Strip(k) => format!("M470F {} {} {} SEND", if stereo(k) { "ST" } else { "CH" }, k + 1, INSERT_NAME[w]),
            Slot::Group(g) => format!("M473 SUB-GROUP {} {} SEND", g + 1, INSERT_NAME[w]),
        }
    }
}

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

/// Insert `w` of a strip or sub-group switched in (its send made, the module pointed at it) or out (the module let
/// go of, if it is still ours, and the send closed).
/// The INSERT point (w 2) has no module: its send made or closed, the ROUTER does the rest.
fn link(at: Slot, w: usize, on: bool) {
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

/// The label of what comes back into the INSERT point of `at` ("" while nothing does).
fn set_ins_label(at: Slot, l: String) {
    let mut r = lock(rack());
    match at {
        Slot::Strip(k) => r.strips[k].ins_label = l,
        Slot::Group(g) => r.groups[g].ins_label = l,
    }
}

// ── the worker ───────────────────────────────────────────────────────────────────────────────────────────────────

struct In {
    src: String,
    r: Option<Reader>,
    cursor: usize,
    /// the head last seen, and when it last moved
    head: Option<usize>,
    moved: Instant,
}

impl In {
    fn new(src: &str) -> In {
        In { src: src.to_string(), r: None, cursor: 0, head: None, moved: Instant::now() }
    }
    /// The engine made this flow again (a rack module's output rebuilt at another width): ours is the old one, closed.
    /// Reading a closed flow re-initialises its files at the old size under the new writer, so it is let go of
    /// unread and opened again.
    fn replaced(&self) -> bool {
        match &self.r {
            Some(Reader::Own(f)) => engine().flow(&self.src).is_none_or(|g| !Arc::ptr_eq(&g, f)),
            _ => false,
        }
    }
    /// Open and moving in the last 300 ms (a module that stopped is not waited for).
    fn alive(&mut self) -> bool {
        let Some(r) = &self.r else { return false };
        let h = r.head();
        if h != self.head {
            self.head = h;
            self.moved = Instant::now();
        }
        h.is_some() && self.moved.elapsed() < Duration::from_millis(300)
    }
    fn avail(&mut self) -> usize {
        let Some(r) = &self.r else { return 0 };
        let Some(head) = r.head() else {
            self.r = None;
            return 0;
        };
        let len = r.len().max(1);
        let mut a = (head + len - self.cursor) % len;
        if a > MAX_BLOCK {
            self.cursor = (head + len - MAX_BLOCK) % len;
            a = MAX_BLOCK;
        }
        a
    }
    fn take(&mut self, n: usize) -> Vec<Vec<f64>> {
        // never a flow the engine has made again since it was opened: reading the old (closed) one re-creates its
        // files at the old size under the new writer (a rack module rebuilding its output: SIGBUS in its worker).
        // Checked right before the read, so the window is as small as it gets.
        if self.replaced() {
            self.r = None;
            return Vec::new();
        }
        let Some(r) = &self.r else { return Vec::new() };
        let len = r.len().max(1);
        let c = r.read(self.cursor, n);
        self.cursor = (self.cursor + n) % len;
        c.into_iter().map(|ch| ch.into_iter().map(f64::from).collect()).collect()
    }
}

/// The summing outputs as the strips want them now: made, or closed when nothing is routed to them any more.
fn sync_dyn_outs() {
    let mut r = lock(rack());
    let want = dyn_wanted(&r.strips, &r.groups);
    for (j, w) in want.iter().enumerate() {
        match (*w, r.dyn_outs[j].is_some()) {
            (true, false) => {
                let (id, label) = dyn_out(j);
                let e = engine();
                let f = Arc::new(MxlFlow::new(&e.shm_base_dir(), &e.domain_id(), &id, &label, RATE, 1, RATE as usize * RING_S, 256, "rack"));
                wbs_mxl::register_flow(f.clone());
                wbs_log::info("faders", &format!("summing output {id} ({label}) made"));
                r.dyn_outs[j] = Some(f);
            }
            (false, true) => {
                if let Some(f) = r.dyn_outs[j].take() {
                    wbs_mxl::unregister_flow(&f.flow_id);
                    f.close();
                    wbs_log::info("faders", &format!("summing output {} closed (nothing routed to it)", f.flow_id));
                }
            }
            _ => {}
        }
    }
}

fn ensure_outs() -> [Arc<MxlFlow>; 3] {
    let mut r = lock(rack());
    std::array::from_fn(|i| {
        if let Some(f) = &r.outs[i] {
            return f.clone();
        }
        let (id, label, ch) = OUTS[i];
        let e = engine();
        let f = Arc::new(MxlFlow::new(&e.shm_base_dir(), &e.domain_id(), id, label, RATE, ch, RATE as usize * RING_S, 256, "rack"));
        wbs_mxl::register_flow(f.clone());
        wbs_log::info("faders", &format!("writing {id} ({ch} ch)"));
        r.outs[i] = Some(f.clone());
        f
    })
}

fn worker() {
    let mut rev = u64::MAX;
    let mut ins: Vec<In> = Vec::new();
    // the inserts' returns (EQ, COMPRESSOR, INSERT): strip k, slot w at k * W + w, sub-group g at (STRIPS + g) * W + w
    // ("" while switched out)
    let mut rets: Vec<In> = (0..(STRIPS + GROUPS) * W).map(|_| In::new("")).collect();
    let mut tries = Instant::now() - Duration::from_secs(10);
    let mut quiet = Instant::now();
    let step = 1.0 - (-1.0 / (RAMP_S * RATE as f64)).exp();
    let outs = ensure_outs();
    // talk into the AUX buses from the INTERCOM's matrix (user, 2026-12-09: "I would like to be able to talk to the AUX
    // busses from the matrix"): COMS's AUX 1 … 4 crosspoints, wbs-coms-aux<n>, summed into each AUX before its M479
    let mut talk: Vec<In> = (1..=4).map(|a| In::new(&format!("wbs-coms-aux{a}"))).collect();
    let mut talk_try = Instant::now() - Duration::from_secs(10);
    loop {
        // asleep (#36: nothing wants the Tap): wait here, then start from now, every input at its head
        if wbs_rackio::demand::wait_awake() {
            quiet = Instant::now();
            for i in ins.iter_mut().chain(rets.iter_mut()).chain(talk.iter_mut()) {
                if let Some(r) = &i.r {
                    i.cursor = r.head().unwrap_or(i.cursor);
                }
            }
        }
        if talk.iter().any(|t| t.r.is_none()) && talk_try.elapsed() >= Duration::from_secs(1) {
            talk_try = Instant::now();
            for t in talk.iter_mut().filter(|t| t.r.is_none()) {
                if let Some(rd) = Reader::open(&t.src) {
                    t.cursor = rd.head().unwrap_or(0);
                    t.r = Some(rd);
                }
            }
        }
        let now_rev = REV.load(Ordering::Acquire);
        if now_rev != rev {
            rev = now_rev;
            // the strips' inputs, then the sub-groups' (at STRIPS + g)
            let want: Vec<String> = { let r = lock(rack()); r.strips.iter().map(|s| s.flow.clone()).chain(r.groups.iter().map(|g| g.flow.clone())).collect() };
            if ins.len() != want.len() {
                ins = want.iter().map(|s| In::new(s)).collect();
            }
            for (i, w) in ins.iter_mut().zip(&want) {
                if i.src != *w {
                    *i = In::new(w);
                }
            }
            let ret_want: Vec<String> = {
                let r = lock(rack());
                (0..(STRIPS + GROUPS) * W)
                    .map(|i| {
                        let at = Slot::of(i / W);
                        if at.wired(&r, i % W) { at.ret(i % W) } else { String::new() }
                    })
                    .collect()
            };
            for (i, w) in rets.iter_mut().zip(&ret_want) {
                if i.src != *w {
                    *i = In::new(w);
                }
            }
            tries = Instant::now() - Duration::from_secs(10);
            if want.iter().all(String::is_empty) {
                lock(rack()).error.clear();
            }
        }
        // a flow made again under us: let go of it before it is read (opened again below)
        for i in ins.iter_mut().chain(rets.iter_mut()) {
            if i.replaced() {
                *i = In::new(&i.src.clone());
                tries = Instant::now() - Duration::from_secs(10);
            }
        }
        if (ins.iter().any(|i| !i.src.is_empty() && i.r.is_none()) || rets.iter().any(|i| !i.src.is_empty() && i.r.is_none())) && tries.elapsed() >= Duration::from_secs(1) {
            tries = Instant::now();
            let mut why: Vec<String> = Vec::new();
            for (i, x) in rets.iter_mut().enumerate() {
                if x.src.is_empty() || x.r.is_some() {
                    continue;
                }
                let (at, w) = (Slot::of(i / W), i % W);
                match Reader::open(&x.src) {
                    Some(rd) => {
                        x.cursor = rd.head().unwrap_or(0);
                        if w == 2 {
                            set_ins_label(at, rd.label());
                        }
                        x.r = Some(rd);
                    }
                    None if w == 2 => {
                        set_ins_label(at, String::new());
                        why.push(format!("{} INSERT: {} not found (dry)", at.name(), x.src))
                    }
                    None => why.push(format!("{} {}: {} not running (dry)", at.name(), INSERT_NAME[w], at.module(w))),
                }
            }
            for (k, i) in ins.iter_mut().enumerate() {
                if i.src.is_empty() || i.r.is_some() {
                    continue;
                }
                let who = if k < STRIPS { format!("CH {}", k + 1) } else { format!("SUB-GROUP {}", k - STRIPS + 1) };
                match Reader::open(&i.src) {
                    Some(rd) if (1..=MAX_CHANNELS).contains(&rd.channels()) => {
                        if rd.rate() != RATE {
                            why.push(format!("{who}: {} Hz (the rack runs at 48 kHz)", rd.rate()));
                        }
                        i.cursor = rd.head().unwrap_or(0);
                        {
                            let mut r = lock(rack());
                            if k < STRIPS {
                                r.strips[k].label = rd.label();
                            } else {
                                r.groups[k - STRIPS].label = rd.label();
                                r.groups[k - STRIPS].channels = rd.channels();
                            }
                        }
                        i.r = Some(rd);
                    }
                    Some(rd) => why.push(format!("{who}: {} channels (1 … {MAX_CHANNELS})", rd.channels())),
                    None => why.push(format!("{who}: {} not found", i.src)),
                }
            }
            lock(rack()).error = why.join("; ");
        } else if ins.iter().chain(rets.iter()).all(|i| i.src.is_empty() || i.r.is_some()) {
            let mut r = lock(rack());
            if !r.error.is_empty() && !r.error.contains("Hz") {
                r.error.clear();
            }
        }
        // the clock: the first input open, else the wall clock (silence)
        let n = match ins.iter().position(|i| i.r.is_some()) {
            Some(lead) => {
                quiet = Instant::now();
                ins[lead].avail()
            }
            None => {
                let n = (RATE as f64 * quiet.elapsed().as_secs_f64()) as usize;
                if n > 0 {
                    quiet = Instant::now();
                }
                n.min(MAX_BLOCK)
            }
        };
        if n == 0 {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        let blocks: Vec<Vec<Vec<f64>>> = ins
            .iter_mut()
            .map(|i| {
                if i.r.is_some() {
                    let a = i.avail().min(n);
                    let mut b = i.take(a);
                    for c in &mut b {
                        c.resize(n, 0.0);
                    }
                    b
                } else {
                    Vec::new()
                }
            })
            .collect();
        let mut buses: [Vec<Vec<f64>>; 3] = std::array::from_fn(|i| vec![vec![0.0; n]; OUTS[i].2]);
        {
            let mut r = lock(rack());
            let any_solo = r.strips.iter().any(|s| s.solo);
            let Rack { strips, groups, sends, .. } = &mut *r;
            for (k, blk) in blocks.iter().take(STRIPS).enumerate() {
                let s = &mut strips[k];
                let t = s.coefs_with(any_solo);
                if blk.is_empty() {
                    // nothing assigned (or nothing coming): no DSP, the gains at their targets for when it does
                    s.g = t;
                    s.peak.clear();
                    continue;
                }
                // ramp every coefficient towards its target
                let mut c = vec![[0.0; NC]; n];
                let mut x = s.g;
                for row in c.iter_mut() {
                    for j in 0..NC {
                        x[j] += (t[j] - x[j]) * step;
                    }
                    *row = x;
                }
                s.g = x;
                if blk.is_empty() {
                    s.peak.clear();
                    continue;
                }
                // SENSITIVITY (ramped across the block), at the strip's width
                let (g0, g1) = (s.gs, sens_gain(s.sens_db));
                s.gs = g1;
                let w = if stereo(k) { 2 } else { 1 };
                let mut sig: Vec<Vec<f64>> = (0..w)
                    .map(|c| {
                        let src = blk.get(c).unwrap_or(&blk[0]);
                        src.iter().enumerate().map(|(i, v)| v * (g0 + (g1 - g0) * (i + 1) as f64 / n as f64)).collect()
                    })
                    .collect();
                // the inserts, EQ then COMPRESSOR, then the INSERT point: out on the send, back from the module or the
                // ROUTER's return (dry if it is not running / nothing is routed there)
                for wh in 0..W {
                    if !(if wh < 2 { s.ins[wh] } else { s.point }) {
                        continue;
                    }
                    let Some(f) = &sends[k][wh] else { continue };
                    wbs_mxl::write_planar(f, &sig);
                    let x = &mut rets[k * W + wh];
                    if x.alive() {
                        let a = x.avail().min(n);
                        let mut b = x.take(a);
                        if b.is_empty() {
                            continue;
                        }
                        for c in &mut b {
                            c.resize(n, 0.0);
                        }
                        sig = (0..w).map(|c| b.get(c).unwrap_or(&b[0]).clone()).collect();
                    }
                }
                let l = &sig[0];
                let rr = if w > 1 { &sig[1] } else { &sig[0] };
                let f = s.post();
                let metered: Vec<Vec<f32>> = if stereo(k) { vec![l.iter().map(|v| (v * f) as f32).collect(), rr.iter().map(|v| (v * f) as f32).collect()] } else { vec![l.iter().map(|v| (v * f) as f32).collect()] };
                peaks(&metered, &mut s.peak);
                apply(l, rr, &c, &mut buses);
            }
            // the sub-groups (M473): group n sums the console's SUB n here, in the same block (no flow, no network),
            // plus its own flow if one is patched; folded to stereo, at its level onto the masters and (mono) the auxes
            for (gi, blk) in blocks.iter().skip(STRIPS).enumerate() {
                let Some(g) = groups.get_mut(gi) else { continue };
                let t = g.coefs();
                let mut c = vec![[0.0; NC]; n];
                let mut x = g.g;
                for row in c.iter_mut() {
                    for j in 0..NC {
                        x[j] += (t[j] - x[j]) * step;
                    }
                    *row = x;
                }
                g.g = x;
                let sub = buses[1][gi].clone();
                let f = g.post();
                let (l, rr) = if blk.is_empty() {
                    peaks(&[sub.iter().map(|v| (v * f) as f32).collect()], &mut g.peak);
                    (sub.clone(), sub)
                } else {
                    let metered: Vec<Vec<f32>> = blk.iter().map(|ch| ch.iter().map(|v| (v * f) as f32).collect()).collect();
                    peaks(&metered, &mut g.peak);
                    let (mut l, mut rr) = fold(blk, n);
                    for i in 0..n {
                        l[i] += sub[i];
                        rr[i] += sub[i];
                    }
                    (l, rr)
                };
                // its inserts, EQ then COMPRESSOR then the INSERT point, on the folded stereo before its level: out on
                // the send, back from the module or the ROUTER's return (dry if not running / nothing routed there)
                let mut st = vec![l, rr];
                for wh in 0..W {
                    if !(if wh < 2 { g.ins[wh] } else { g.point }) {
                        continue;
                    }
                    let Some(f) = &sends[STRIPS + gi][wh] else { continue };
                    wbs_mxl::write_planar(f, &st);
                    let x = &mut rets[(STRIPS + gi) * W + wh];
                    if x.alive() {
                        let a = x.avail().min(n);
                        let mut b = x.take(a);
                        if b.is_empty() {
                            continue;
                        }
                        for c in &mut b {
                            c.resize(n, 0.0);
                        }
                        st = (0..2).map(|c| b.get(c).unwrap_or(&b[0]).clone()).collect();
                    }
                }
                apply(&st[0], &st[1], &c, &mut buses);
            }
            // the INTERCOM's talk into each AUX (before its master)
            for (a, t) in talk.iter_mut().enumerate() {
                if t.replaced() { *t = In::new(&t.src.clone()); continue; }
                if t.r.is_none() { continue; }
                let got = t.avail().min(n);
                if let Some(c) = t.take(got).into_iter().next() {
                    for (o, v) in buses[2][a].iter_mut().zip(c) { *o += v; }
                }
            }
            // the AUX masters (M479), ramped
            let Rack { aux_masters, aux_g, .. } = &mut *r;
            for a in 0..4 {
                let t = aux_masters[a].gain();
                let mut g = aux_g[a];
                for v in buses[2][a].iter_mut() {
                    g += (t - g) * step;
                    *v *= g;
                }
                aux_g[a] = g;
            }
            let bus_peak = &mut r.bus_peak;
            for (i, b) in buses.iter().enumerate() {
                let f: Vec<Vec<f32>> = b.iter().map(|c| c.iter().map(|v| *v as f32).collect()).collect();
                peaks(&f, &mut bus_peak[i]);
            }
        }
        for (f, b) in outs.iter().zip(&buses) {
            wbs_mxl::write_planar(f, b);
        }
        // each SUB and AUX on its own summing output, while something is routed to it
        sync_dyn_outs();
        let dyn_outs = lock(rack()).dyn_outs.clone();
        for (j, f) in dyn_outs.iter().enumerate() {
            if let Some(f) = f {
                let ch = if j < SUBS { &buses[1][j] } else { &buses[2][j - SUBS] };
                wbs_mxl::write_planar(f, std::slice::from_ref(ch));
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

// ── kept ─────────────────────────────────────────────────────────────────────────────────────────────────────────

fn file() -> PathBuf {
    wbs_log::log_path().with_file_name("faders.json")
}

fn save() {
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

fn restore() {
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

/// The saved sub-groups (none in an older file; one from before the inserts: both in, as a new group's).
fn load_groups(v: &Value, groups: &mut [Group]) {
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

/// A saved rack into the strips (older files: six subs, auxes without ON, the EQ in as a new strip's).
fn load_into(v: &Value, strips: &mut [Strip]) {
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
            // an older file has six: the rest stay off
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

static STARTED: OnceLock<()> = OnceLock::new();

/// The rack as it was saved, receiving again, its three transmitters on.
pub fn start() {
    if STARTED.set(()).is_err() {
        return;
    }
    restore();
    REV.fetch_add(1, Ordering::AcqRel);
    std::thread::Builder::new().name("faders".into()).spawn(worker).ok();
    // the inserts saved switched in (and the INSERT points' sends): wired to their modules again once the racks are up
    std::thread::spawn(|| {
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

    #[test]
    fn devices_channels_groups_buses() {
        let d = devices();
        let ids: Vec<&str> = d.iter().map(|x| x.id.as_str()).collect();
        let mut want: Vec<String> = (1..=STRIPS).map(|n| format!("ch{n}")).collect();
        want.extend((1..=GROUPS).map(|n| format!("sg{n}")));
        want.push("master".into());
        want.extend((1..=SUBS).map(|n| format!("sub{n}")));
        want.extend((1..=4).map(|n| format!("aux{n}")));
        assert_eq!(ids, want);
        assert!(d[..STRIPS].iter().all(|x| x.kind == "channel"));
        assert!(d[STRIPS..].iter().all(|x| x.kind == "bus"));
        assert_eq!(d.iter().find(|x| x.id == "aux2").unwrap().writes[0], "wbs-faders-aux");
    }

    fn run(s: &Strip, l: f64, r: f64) -> [Vec<Vec<f64>>; 3] {
        let mut buses: [Vec<Vec<f64>>; 3] = std::array::from_fn(|i| vec![vec![0.0; 1]; OUTS[i].2]);
        apply(&[l], &[r], &[s.coefs()], &mut buses);
        buses
    }

    #[test]
    fn sub_groups_fold_and_route() {
        // 5.1: L R C LFE Ls Rs → left = L + C/√2 + Ls/√2, no LFE
        let b = vec![vec![1.0], vec![0.0], vec![1.0], vec![9.0], vec![1.0], vec![0.0]];
        let (l, r) = fold(&b, 1);
        let c = std::f64::consts::FRAC_1_SQRT_2;
        assert!((l[0] - (1.0 + 2.0 * c)).abs() < 1e-12 && (r[0] - c).abs() < 1e-12);
        // mono to both
        let (l, r) = fold(&[vec![0.5]], 1);
        assert_eq!((l[0], r[0]), (0.5, 0.5));
        // a group onto the masters at its level, no pan; its aux off its mono sum
        let mut g = Group::new();
        g.aux[1] = Aux { level_db: 0.0, pre: false, on: true };
        let k = g.coefs();
        assert_eq!((k[0], k[1]), (1.0, 1.0));
        assert_eq!(k[AUX0 + 1], 1.0);
        assert!(k[2..AUX0].iter().all(|x| *x == 0.0), "never onto the subs");
        g.on = false;
        assert!(g.coefs().iter().all(|x| *x == 0.0), "OFF: nothing post");
        // its aux makes the aux's summing output
        let w = dyn_wanted(&[], &[Group::new()]);
        assert!(w.iter().all(|x| !x), "nothing sent yet");
        let mut g2 = Group::new();
        g2.flow = "x".into();
        g2.aux[3] = Aux { level_db: -6.0, pre: true, on: true };
        assert!(dyn_wanted(&[], &[g2])[SUBS + 3]);
        assert!(own_out("wbs-faders-master") && own_out("wbs-faders-a2") && own_out("wbs-faders-sub") && own_out("wbs-faders-s3") && !own_out("wbs-place-mix"));
    }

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
        assert!((fader_gain(99.0) - 1.0).abs() < 1e-12, "no more than 0 dB");
        // CH ON off: nothing anywhere post-fader
        let mut s = Strip::new();
        s.on = false;
        assert!(s.coefs()[..8].iter().all(|c| *c == 0.0));
    }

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
        // a stereo strip at the centre: left into the odd, right into the even
        s.pan = 0.0;
        let b = run(&s, 1.0, 0.5);
        let c = std::f64::consts::FRAC_1_SQRT_2;
        assert!((b[1][0][0] - c).abs() < 1e-12 && (b[1][1][0] - 0.5 * c).abs() < 1e-12);
        // the master: M1 left, M2 right
        s.m1 = true;
        let b = run(&s, 1.0, 0.5);
        assert!((b[0][0][0] - c).abs() < 1e-12 && b[0][1][0] == 0.0, "M2 off: nothing on the right");
    }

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

    #[test]
    fn older_files_load_group_inserts() {
        // a file from before the sub-groups had inserts: both come up in, as a new group's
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
        // clear of the sub-groups' (.31 … .38) and the INTERCOM's (.41 … .48)
        let n = |id: String| id.rsplit_once('.').map(|(_, n)| n.parse::<usize>().unwrap()).unwrap_or(1);
        assert!((0..STRIPS).flat_map(|k| [insert_module(k, 0), insert_module(k, 1)]).all(|id| !(31..=48).contains(&n(id))));
        assert_eq!(rack_out("M406B.2"), "wbs-rack-m406b-2");
        assert_eq!(send_flow(0, 0), "wbs-faders-filt-1");
        assert_eq!(send_flow(9, 1), "wbs-faders-comp-10");
        // the order: SENS, FILTER, COMPRESSOR, fader
        assert_eq!(after_inserts(0, "in", [false, false]), "in", "straight");
        assert_eq!(after_inserts(0, "in", [true, false]), "wbs-rack-m462b-11");
        assert_eq!(after_inserts(0, "in", [false, true]), "wbs-rack-m466");
        assert_eq!(after_inserts(0, "in", [true, true]), "wbs-rack-m466", "the compressor last");
        assert_eq!(insert_feed(0, "in", [true, true], 1), "wbs-rack-m462b-11", "the comp's send carries the EQ's output");
        assert_eq!(insert_feed(0, "in", [false, true], 1), "in");
        assert_eq!(insert_feed(0, "in", [true, true], 0), "in", "the EQ is fed the input");
        // the sub-groups' own
        assert_eq!((group_insert_module(0, 0), group_insert_module(7, 0)), ("M462B.31".to_string(), "M462B.38".to_string()));
        assert_eq!((group_insert_module(0, 1), group_insert_module(7, 1)), ("M466.31".to_string(), "M466.38".to_string()));
        assert_eq!((group_send_flow(0, 0), group_send_flow(7, 1)), ("wbs-faders-gfilt-1".to_string(), "wbs-faders-gcomp-8".to_string()));
        assert_eq!(Slot::Group(2).label(0), "M473 SUB-GROUP 3 EQ SEND");
        assert_eq!(Slot::Group(0).channels(), 2, "a group's send is its folded stereo");
        assert!(own_out("wbs-faders-gfilt-1") && own_out("wbs-faders-gcomp-8") && own_out("wbs-faders-filt-24") && !own_out("wbs-faders-gfilt-9"), "the sends are the rack's own");
        // every id a valid rack id (MODEL or MODEL.n, n 2 … 99)
        for id in (0..STRIPS).flat_map(|k| [insert_module(k, 0), insert_module(k, 1)]).chain((0..GROUPS).flat_map(|g| [group_insert_module(g, 0), group_insert_module(g, 1)])) {
            if let Some((_, n)) = id.split_once('.') {
                assert!((2..=99).contains(&n.parse::<u32>().unwrap()), "{id}");
            }
        }
        let all: std::collections::HashSet<String> = (0..STRIPS).flat_map(|k| [insert_module(k, 0), insert_module(k, 1)]).chain((0..GROUPS).flat_map(|g| [group_insert_module(g, 0), group_insert_module(g, 1)])).collect();
        assert_eq!(all.len(), (STRIPS + GROUPS) * 2, "no module wired twice");
        assert!((20.0 * sens_gain(6.0).log10() - 6.0).abs() < 1e-9);
        assert!((20.0 * sens_gain(40.0).log10() - 20.0).abs() < 1e-9, "no more than +20");
        assert!((20.0 * sens_gain(-40.0).log10() + 20.0).abs() < 1e-9, "no less than −20");
    }

    #[test]
    fn the_insert_points() {
        // strips: send at the strip's width, back from the ROUTER's INS CH n
        assert_eq!(Slot::Strip(0).send(2), "wbs-faders-ins-1");
        assert_eq!(Slot::Strip(23).ret(2), "wbs-router-ins-ch-24");
        assert_eq!(Slot::Strip(2).label(2), "M470F CH 3 INSERT SEND");
        assert_eq!(Slot::Strip(0).channels(), 1);
        // groups: 2 ch, back from INS SG n
        assert_eq!(Slot::Group(0).send(2), "wbs-faders-gins-1");
        assert_eq!(Slot::Group(7).ret(2), "wbs-router-ins-sg-8");
        assert_eq!(Slot::Group(4).label(2), "M473 SUB-GROUP 5 INSERT SEND");
        // the EQ / COMPRESSOR returns are still the modules' outputs
        assert_eq!(Slot::Group(0).ret(0), "wbs-rack-m462b-31");
        assert_eq!(Slot::Strip(8).ret(0), "wbs-rack-m462a-11");
        assert!(own_out("wbs-faders-ins-24") && own_out("wbs-faders-gins-8") && !own_out("wbs-router-ins-ch-1"), "the sends are the rack's own");
        // out from the start; an older file: out; a saved one kept
        assert!(!Strip::new().point && !Group::new().point);
        let v = serde_json::json!({"channels": [{"flow": "x"}, {"ins": true}], "groups": [{"flow": ""}, {"ins": true}]});
        let mut strips = vec![Strip::new(), Strip::new()];
        let mut groups = vec![Group::new(), Group::new()];
        load_into(&v, &mut strips);
        load_groups(&v, &mut groups);
        assert!(!strips[0].point && strips[1].point && !groups[0].point && groups[1].point);
    }

    #[test]
    fn the_defaults() {
        let s = Strip::new();
        assert!(s.on && !s.solo && s.m1 && s.m2 && s.subs.iter().all(|b| !b) && s.level_db == 0.0 && s.pan == 0.0);
        assert!(s.aux.iter().all(|a| a.level_db == -60.0 && !a.pre && a.on));
        assert!((0..STRIPS).all(|k| !stereo(k)), "sixteen mono");
    }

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
