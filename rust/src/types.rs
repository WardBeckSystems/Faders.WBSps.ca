// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The typed GET /api/faders reply (XTM.WBSps.ca#22: one typed state schema for the faces and the crates).
//!
//! Why: the face (web/faders.ts) reads this reply. These structs give its JSON Schema (`schema/faders.schema.json`,
//! written by the test `schema_is_current`), and the XTM makes the TypeScript types of the face from that file
//! (XTM tools/gen-types.mjs → web/api-types.ts). A field renamed here then fails `npx tsc --noEmit` in the XTM.
//!
//! The JSON is the same as the `json!` reply before: the same keys in the same order (serde_json preserve_order).
//! The test `same_json_as_before` checks it.
//!
//! The names of the structs are the names of the TypeScript types.

use schemars::JsonSchema;
use serde::Serialize;

/// One AUX send of a strip or a sub-group. Why: the AUX keys and knobs of the M470A and the M473 draw from it.
#[derive(Serialize, JsonSchema)]
pub struct Aux {
    /// The send level, dB (−60 = OFF … +10).
    pub level_db: f64,
    /// PRE: before the fader (still × CH ON).
    pub pre: bool,
    /// The ON key of the send (off = silent).
    pub on: bool,
}

/// One M470F channel. Why: the M470F draws itself from it.
#[derive(Serialize, JsonSchema)]
pub struct FaderCh {
    /// The channel number, 1 … 128.
    pub ch: usize,
    pub stereo: bool,
    /// The MXL flow of the channel ("" for none).
    pub flow: String,
    pub label: String,
    /// The SENSITIVITY trim of the input, dB (−20 … +20).
    pub sens_db: f64,
    /// The EQ insert is in.
    pub filt: bool,
    /// The COMPRESSOR insert is in.
    pub comp: bool,
    /// The EQ module of the channel (M462B.11 …).
    pub filt_module: String,
    /// The COMPRESSOR module of the channel (M466 …).
    pub comp_module: String,
    /// The INSERT point is in (after the COMPRESSOR, before the fader).
    pub ins: bool,
    /// The flow of the INSERT send.
    pub ins_send: String,
    /// The ROUTER return of the INSERT point (INS CH n).
    pub ins_ret: String,
    /// What comes back on the INSERT return ("" for nothing).
    pub ins_label: String,
    /// The fader, dB (−80 = OFF … +15; 0 = unity, the −15 mark).
    pub level_db: f64,
    /// PAN: −1 left … +1 right.
    pub pan: f64,
    /// PUSH, the depth: −1 closer … +1 away.
    pub push: f64,
    /// PICK, the height (the field is still `pull`): −1 down … +1 up.
    pub pull: f64,
    /// CH ON.
    pub on: bool,
    /// SOLO in place.
    pub solo: bool,
    /// The assign to MASTER 1 (left).
    pub m1: bool,
    /// The assign to MASTER 2 (right).
    pub m2: bool,
    /// SUB 1 … 8.
    pub subs: Vec<bool>,
    /// The GCA the strip is on: 1 … 8, 0 for none.
    pub gca: usize,
    /// AUX 1 … 4.
    pub aux: Vec<Aux>,
    /// The peak of each channel of the strip, dBFS (−120 for silence).
    pub dbfs: Vec<f64>,
}

/// One M473 sub-group: a flow of any width, its level and ON onto M1 / M2 (folded to stereo) and the four AUX. Why:
/// the SUMMING tab draws it.
#[derive(Serialize, JsonSchema)]
pub struct Group {
    /// The sub-group number, 1 … 8.
    pub group: usize,
    /// The SUB bus that the sub-group takes (the same number).
    pub sub: usize,
    /// The flow added beside the SUB bus ("" for none).
    pub flow: String,
    pub label: String,
    /// The number of channels of the flow (1 without a flow).
    pub channels: usize,
    /// The EQ insert is in (M462B.31 …).
    pub filt: bool,
    /// The COMPRESSOR insert is in (M466.31 …).
    pub comp: bool,
    pub filt_module: String,
    pub comp_module: String,
    /// The INSERT point is in.
    pub ins: bool,
    pub ins_send: String,
    /// The ROUTER return of the INSERT point (INS SG n).
    pub ins_ret: String,
    /// What comes back on the INSERT return ("" for nothing).
    pub ins_label: String,
    /// The LEVEL, dB.
    pub level_db: f64,
    pub on: bool,
    pub m1: bool,
    pub m2: bool,
    /// AUX 1 … 4.
    pub aux: Vec<Aux>,
    /// The peak of each channel, dBFS.
    pub dbfs: Vec<f64>,
}

/// An AUX master (M479). Why: the M479 face draws from it.
#[derive(Serialize, JsonSchema)]
pub struct AuxMaster {
    /// The level, dB (−60 = OFF … +10).
    pub level_db: f64,
    pub on: bool,
    /// The INTERCOM talk into this AUX (wbs-coms-aux<n>) is read now.
    pub talk: bool,
}

/// One transmitter of the rack and its levels. Why: the bus meters read it.
#[derive(Serialize, JsonSchema)]
pub struct Bus {
    pub flow: String,
    /// The peak of each channel, dBFS.
    pub dbfs: Vec<f64>,
}

/// The three transmitters of the rack. Why: GET gives MASTER, SUB and AUX by name.
#[derive(Serialize, JsonSchema)]
pub struct Buses {
    /// wbs-faders-master, 2 channels.
    pub master: Bus,
    /// wbs-faders-sub, 8 channels.
    pub sub: Bus,
    /// wbs-faders-aux, 4 channels.
    pub aux: Bus,
}

/// The bus of a summing output. Why: the face tells SUB n from AUX n.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum OutBus {
    Sub,
    Aux,
}

/// A summing output that the rack made on demand (wbs-faders-s<n>, wbs-faders-a<n>). Why: the face lists the outputs
/// that run now.
#[derive(Serialize, JsonSchema)]
pub struct SumOut {
    pub flow: String,
    pub label: String,
    pub bus: OutBus,
    /// SUB n or AUX n.
    pub n: usize,
}

/// A GCA master (M470G): one fader over every strip assigned to it. Why: the GCA rack of the SUMMING tab draws from it.
#[derive(Serialize, JsonSchema)]
pub struct Gca {
    /// The GCA number, 1 … 8.
    pub gca: usize,
    /// The level, dB (−80 = OFF … +15; 0 = unity, the −15 mark).
    pub level_db: f64,
    pub on: bool,
    /// The strips on it, 1 … 128.
    pub strips: Vec<usize>,
}

/// The GET /api/faders reply. Why: the face polls it ten times a second.
#[derive(Serialize, JsonSchema)]
pub struct Faders {
    /// The 128 M470F channels.
    pub channels: Vec<FaderCh>,
    /// The eight M473 sub-groups.
    pub groups: Vec<Group>,
    /// The four AUX masters (M479).
    pub aux_masters: Vec<AuxMaster>,
    /// The eight GCA masters (M470G).
    pub gcas: Vec<Gca>,
    pub buses: Buses,
    /// The summing outputs now.
    pub outs: Vec<SumOut>,
    pub error: String,
}
