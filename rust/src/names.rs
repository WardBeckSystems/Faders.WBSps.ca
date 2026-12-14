// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The names of the wiring of the rack: the insert module of each strip and group, and the send and return flows.
//!
//! Why a separate file: the names are pure functions. The API, the inserts, the signal path (plugin.rs) and the tests
//! use them, and other modules depend on the same names (the FILTERS and COMPRESSOR racks, the ROUTER).

use crate::{INSERTS, PLACED, WIDE};

/// Gives the rack module of insert `which` (0 EQ, 1 COMPRESSOR) of strip `k` (0-based).
///
/// - EQ, by bank of eight (user, 2026-12-10): CH 1-8 the M462Bs, 9-16 the M462As, 17-24 the M462s, copies .11 … .18.
///   CH 25-48 use the same three models at copies .51 … .58.
/// - COMPRESSOR: CH n → M466.n. CH 25-48 → M466.51 … M466.74.
/// - CH 49-128 (user, 2026-12-13: "Make the console 128 channels wide"): copy 100 + n of both, the EQ model going on
///   round by bank (CH 49-56 M462B.149 … .156, 57-64 M462A.157 …, 65-72 M462.165 …), the COMPRESSOR M466.149 … .228.
///   Copies 1-99 were full (the sub-groups' .31-.38, the INTERCOM's .41-.48), so the racks take copies up to 999.
///
/// Why: each strip has its own modules in the FILTERS and COMPRESSOR racks. No two strips share a module.
pub fn insert_module(k: usize, which: usize) -> String {
    if k >= WIDE {
        let model = if which == 0 { ["M462B", "M462A", "M462"][(k / 8) % 3] } else { "M466" };
        return format!("{model}.{}", 101 + k);
    }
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
/// Gives the rack module of insert `which` of sub-group `g` (0-based): M462B.31 … .38, M466.31 … .38.
///
/// Why: the sub-groups have their own modules, apart from the strips.
pub fn group_insert_module(g: usize, which: usize) -> String {
    format!("{}.{}", if which == 0 { "M462B" } else { "M466" }, 31 + g)
}
/// Gives the flow of the INSERT point send of strip `k`. Why: the ROUTER patches it.
pub fn ins_send_flow(k: usize) -> String {
    format!("wbs-faders-ins-{}", k + 1)
}
/// Gives the flow of the INSERT point send of sub-group `g`. Why: the ROUTER patches it.
pub fn group_ins_send_flow(g: usize) -> String {
    format!("wbs-faders-gins-{}", g + 1)
}
/// Gives the INSERT point return of strip `k`: the insert return destination of the ROUTER. Why: the worker reads it.
pub fn ins_ret_flow(k: usize) -> String {
    format!("wbs-router-ins-ch-{}", k + 1)
}
/// Gives the INSERT point return of sub-group `g` in the ROUTER. Why: the worker reads it.
pub fn group_ins_ret_flow(g: usize) -> String {
    format!("wbs-router-ins-sg-{}", g + 1)
}
/// Gives the flow that sub-group `g` sends to its insert `which` (2 channels). Why: the insert module takes it as its source.
pub fn group_send_flow(g: usize, which: usize) -> String {
    format!("wbs-faders-g{}-{}", INSERTS[which], g + 1)
}
/// Gives the output flow of a rack module, with the same name as apps/racks gives it. Why: the return of an insert.
pub fn rack_out(id: &str) -> String {
    format!("wbs-rack-{}", id.to_ascii_lowercase().replace('.', "-"))
}
/// Gives the flow that strip `k` sends to its insert `which`. Why: the insert module takes it as its source.
pub fn send_flow(k: usize, which: usize) -> String {
    format!("wbs-faders-{}-{}", INSERTS[which], k + 1)
}
/// Gives the flow that carries the signal of strip `k` after its inserts (`flow`: its input).
///
/// Why: the signal path shows where the signal of a strip comes from.
pub fn after_inserts(k: usize, flow: &str, ins: [bool; 2]) -> String {
    match (ins[0], ins[1]) {
        (_, true) => rack_out(&insert_module(k, 1)),
        (true, false) => rack_out(&insert_module(k, 0)),
        _ => flow.to_string(),
    }
}
/// Gives the flow that feeds insert `which` of strip `k`: the input, or the output of the EQ when both inserts are in.
///
/// Why: the signal path of an insert send.
pub fn insert_feed(k: usize, flow: &str, ins: [bool; 2], which: usize) -> String {
    if which == 1 && ins[0] { rack_out(&insert_module(k, 0)) } else { flow.to_string() }
}
