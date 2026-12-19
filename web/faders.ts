/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The client of the FADERS rack: the state of the console from the TAP, its constants, and the changes to it.
 *
 * Why a separate file: the TAP does the mixing (Faders.WBSps.ca/rust, /api/faders). The faces only show the state and
 * send the changes.
 *
 * - The M470F channels (user, 2026-12-09: "so i think we need to make 16 mono channels and routers"; now 128). Channel
 *   n is position n of the placement: its name and level.
 * - The eight M473 sub-groups of the SUMMING tab (summing.ts).
 * - Each strip has a fader, PAN and CH ON onto MASTER 1 / 2, the SUB buses (in pairs, PAN between them) and the four
 *   AUX sends (before or after the fader). The TAP transmits MASTER, SUB and AUX as three flows.
 *
 * This file polls GET /api/faders ten times a second while the rack shows. It shows a change at once and sends it. The
 * next poll gives the TAP's state.
 *
 * Used by: index.ts, M470F.ts, summing.ts, console-inserts.ts and the other files of this face; Channels.WBSps.ca
 * (through src/modules/console-size.ts).
 */

import { ShownTimer } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';

/** The address of the TAP. Why: the TAP does the mixing and keeps the state. */
const DAEMON = tapBase();

/**
 * The types of GET /api/faders: Aux, FaderCh, Group, AuxMaster, Bus, Buses, SumOut, OutBus and the reply, Faders; and
 * of the POST body, FadersPost.
 *
 * Why: they come from the Rust structs of the TAP (rust/src/types.rs and body.rs → rust/schema/faders*.schema.json →
 * tools/gen-types.mjs of the XTM → api-types.ts). A field renamed in Rust then fails the type check here (#22).
 */
export type { Aux, FaderCh, Group, AuxMaster, Gca, Bus, Buses, SumOut, OutBus, Faders, FadersPost } from './api-types';
import type { Aux, Bus, FaderCh, Faders, FadersPost, Gca, Group } from './api-types';
/** An INSERT return: the ROUTER destination INS CH n / INS SG n (apps/router of the TAP, out 13 … 44). `inputs`: what
 *  is routed there. `channels` > 0 while its flow runs (no flow while nothing is routed). */
export interface InsReturn { flow: string; label: string; inputs: string[]; channels: number }
/** The owner of an INSERT return: a channel ('ch') or a sub-group ('sg'). */
export type InsKind = 'ch' | 'sg';

/**
 * The number of channels: 128, sixteen banks of eight (user, 2026-12-10: "I would like there to be 24 faders. 3 racks
 * of 8"; 2026-12-12: "add channel 25-48 and their routers and channels accordingly. These are not placed. just wild
 * user specific usages"; 2026-12-13: "Make the console 128 channels wide"). A channel costs the TAP nothing until a
 * flow is assigned to it, and a bank of the face is built only when its tab first shows (index.ts drawShown).
 */
export const CHANNELS = 128;
/** The number of channels that a placement fills (25 … 128 are the user's own). */
export const PLACED = 24;
/** The console's width before 2026-12-13: CH 49 on take insert copies 100 + n (filtId, compId). */
const WIDE = 48;
/** The number of M473 sub-groups. */
export const GROUPS = 8;
/** The number of SUB buses, SUB 1-8 (user, 2026-12-06: "make 8 subs please"). */
export const SUBS = 8;
/** The range of SENS, the input trim: ±20 dB. */
export const SENS_MIN = -20, SENS_MAX = 20;
/** Gives the id of copy `k` of model `m`: "M466" for 1, else "M466.k". Why: copy 1 of a rack module has no number. */
const nth = (m: string, k: number) => (k === 1 ? m : `${m}.${k}`);
/** Gives the EQ module of CH n, between the router and the fader (user, 2026-12-10): M462B.11 … .18 for CH 1-8,
 *  M462A.11 … .18 for 9-16, M462.11 … .18 for 17-24, then the same at .51 … .58 for 25-48. CH 49-128: copy 100 + n,
 *  the model going round by bank (M462B.149 … .156, M462A.157 …). Why: the same as insert_module of the TAP
 *  (Faders.WBSps.ca/rust names.rs); console-inserts.ts draws them. */
export const filtId = (ch: number) => {
  if (ch > WIDE) return `${['M462B', 'M462A', 'M462'][Math.floor((ch - 1) / 8) % 3]}.${100 + ch}`;
  const k = (ch - 1) % PLACED;
  return `${['M462B', 'M462A', 'M462'][Math.floor(k / 8)]}.${(ch > PLACED ? 51 : 11) + (k % 8)}`;
};
/** Gives the COMPRESSOR module of CH n: M466, M466.2 … .24, then M466.51 … .74 for 25-48 (.31 … .48 are the sub-groups'
 *  and the INTERCOM's), M466.149 … .228 for 49-128. Why: the same as insert_module of the TAP. */
export const compId = (ch: number) => (ch > WIDE ? `M466.${100 + ch}` : ch > PLACED ? `M466.${50 + ch - PLACED}` : nth('M466', ch));
/** The ranges of the fader and the AUX sends, dB. The bottom is off. Why: the same ranges as the TAP. */
export const FADER_OFF = -80, FADER_MAX = 15, AUX_OFF = -60, AUX_MAX = 10;
/**
 * The taper of the P&G fader (user, 2026-12-07: "0 at the top", the photograph of the fader of the console): 0 at the
 * top, then the attenuation 5 10 15 20 30 40 50 60 70, down to ∞ (off, FADER_OFF). Each mark is where the scale of the
 * photograph has it (0 = the bottom of the travel, 1 = the top).
 * The levels here are the gain: the top (mark 0) is +15 dB and unity (0 dB) is the mark −15, where a fader starts
 * (user, 2026-12-16: "across all things 0 is the top and -15 is unity and the starting point").
 * FADER_RANGE in Faders.WBSps.ca/rust is the same −80 … +15.
 *
 * Why: the cap must sit at the same mark as on the real fader.
 */
export const FADER_TAPER: [number, number][] = [
  [15, 1], [10, 0.8784], [5, 0.7621], [0, 0.6315], [-5, 0.517], [-15, 0.3918], [-25, 0.2683], [-35, 0.1556],
  [-45, 0.1002], [-55, 0.0465], [FADER_OFF, 0],
];
/** Gives the level as the scale of the fader reads it: 0 at the top, −15 at unity. Why: the words of a fader agree with
 *  its marks. */
export const faderMark = (db: number): string => (db <= FADER_OFF ? 'OFF' : db === 0 ? '−15 dB (unity)' : db >= FADER_MAX ? '0 dB (full)' : `−${(FADER_MAX - db).toFixed(1)} dB`);
/** Gives the position of the cap for a level in dB: 0 bottom … 1 top. Why: the faders draw the cap from the level. */
export function faderPos(db: number): number {
  const v = Math.max(FADER_OFF, Math.min(FADER_MAX, db));
  for (let i = 1; i < FADER_TAPER.length; i++) {
    const [d0, p0] = FADER_TAPER[i - 1], [d1, p1] = FADER_TAPER[i];
    if (v >= d1) return p1 + ((v - d1) / (d0 - d1)) * (p0 - p1);
  }
  return 0;
}
/** Gives the level in dB for a position of the cap, to 0.5 dB (the bottom is off). Why: a drag sets the level. */
export function faderDb(pos: number): number {
  const p = Math.max(0, Math.min(1, pos));
  for (let i = 1; i < FADER_TAPER.length; i++) {
    const [d0, p0] = FADER_TAPER[i - 1], [d1, p1] = FADER_TAPER[i];
    if (p >= p1) return Math.round((d1 + ((p - p1) / (p0 - p1)) * (d0 - d1)) * 2) / 2;
  }
  return FADER_OFF;
}
/** The transmitters of the rack. Why: a channel must not take them (a loop). */
export const OWN = ['wbs-faders-master', 'wbs-faders-sub', 'wbs-faders-aux'];

/** Gives channel `ch` with the defaults of the TAP. Why: the face draws the rack before the first poll. */
const freshCh = (ch: number): FaderCh => ({
  ch, stereo: false, flow: '', label: '', sens_db: 0, filt: true, comp: false, filt_module: '', comp_module: '', ins: false, ins_send: '', ins_ret: '', ins_label: '',
  level_db: 0, pan: 0, push: 0, pull: 0, on: true, solo: false, m1: true, m2: true,
  subs: Array(SUBS).fill(false), gca: 0, aux: Array.from({ length: 8 }, () => 0).map(() => ({ level_db: AUX_OFF, pre: false, on: true })), dbfs: [],
});
/** Gives a bus without levels. */
const freshBus = (flow: string): Bus => ({ flow, dbfs: [] });
/** Gives sub-group `group` with the defaults of the TAP. */
const freshGroup = (group: number): Group => ({
  group, sub: group, flow: '', label: '', channels: 0, filt: true, comp: true, filt_module: '', comp_module: '', ins: false, ins_send: '', ins_ret: '', ins_label: '',
  level_db: 0, on: true, m1: true, m2: true, aux: Array.from({ length: 8 }, () => 0).map(() => ({ level_db: AUX_OFF, pre: false, on: true })), dbfs: [],
});

/** The state of the console, its poll and its changes. Why: one client for all the racks of the console. */
class FadersClient {
  s: Faders = { channels: [], groups: [], aux_masters: [], gcas: [], buses: { master: freshBus(OWN[0]), sub: freshBus(OWN[1]), aux: freshBus(OWN[2]) }, outs: [], error: '' };
  /** True when the last poll got an answer from the TAP. */
  online = false;
  /** Goes up by 1 at each new state. Why: the views paint only after a change. */
  stamp = 0;
  private listeners = new Set<() => void>();
  private shape = '';
  private timer = new ShownTimer(100, () => void this.poll());
  private busy = false;
  /** The INSERT returns as the ROUTER has them (GET /api/router, once a second while the faders show). */
  ret: Record<InsKind, InsReturn[]> = { ch: [], sg: [] };
  private polls = 0;

  /** Calls `cb` when the shape of the console changes. Why: the views draw their racks again. */
  onChange(cb: () => void): void { this.listeners.add(cb); }
  /** Calls each listener. */
  private emit(): void { this.listeners.forEach((cb) => cb()); }
  /** Polls only while `el` shows. Why: a hidden view must not load the TAP ("lazy off screen"). */
  watch(el: Element): void { this.timer.watch(el); }

  /** Gives channel `n`, or its defaults before the first poll. */
  ch(n: number): FaderCh {
    return this.s.channels.find((c) => c.ch === n) ?? freshCh(n);
  }

  /**
   * Gets GET /api/faders (and each 10th time the INSERT returns) and tells the listeners when the shape changes.
   *
   * Why: the meters change each poll, but the modules are drawn again only on a change of shape.
   */
  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const d: Partial<Faders> = await (await fetch(`${DAEMON}/api/faders`, { cache: 'no-store' })).json();
      this.s = { channels: d.channels ?? [], groups: d.groups ?? [], aux_masters: d.aux_masters ?? [], gcas: d.gcas ?? [], buses: d.buses ?? this.s.buses, outs: d.outs ?? [], error: d.error ?? '' };
      this.online = true;
      this.stamp++;
    } catch {
      if (this.online) { this.online = false; this.stamp++; this.shape = ''; this.emit(); }
      else if (!this.shape) { this.shape = 'off'; this.emit(); }
      return;
    } finally {
      this.busy = false;
    }
    if (this.polls++ % 10 === 0) await this.pollReturns();
    // Draw again only when a value other than the meters (and the fader in the hand) changed.
    const shape = JSON.stringify([[this.ret.ch, this.ret.sg].map((l) => l.map((r) => [r.inputs, r.channels > 0])),this.s.channels.map((c) => [c.flow, c.label, c.on, c.solo, c.filt, c.comp, c.ins, c.ins_label, c.m1, c.m2, c.subs, c.gca, c.aux.map((a) => [a.pre, a.on])]),
      this.s.groups.map((g) => [g.flow, g.label, g.channels, g.ins, g.ins_label, g.on, g.m1, g.m2, g.aux.map((a) => [a.pre, a.on])]), this.s.aux_masters.map((a) => a.on), this.s.error]);
    if (shape !== this.shape) { this.shape = shape; this.emit(); }
  }

  /** Gets the INSERT returns of the ROUTER (an older TAP has none). Why: the INSERT RETURN screws show them. */
  private async pollReturns(): Promise<void> {
    try {
      const d = await (await fetch(`${DAEMON}/api/router`, { cache: 'no-store' })).json();
      const outs: any[] = Array.isArray(d?.outputs) ? d.outputs : [];
      const of = (k: string) => outs.filter((o) => o?.kind === k).sort((a, b) => a.n - b.n)
        .map((o) => ({ flow: String(o.flow ?? ''), label: String(o.label ?? ''), inputs: Array.isArray(o.inputs) ? o.inputs.map(String) : [], channels: +o.channels || 0 }));
      this.ret = { ch: of('ins_ch'), sg: of('ins_sg') };
    } catch { /* The router answers with the rest. */ }
  }

  /** Gives INSERT return n of a strip ('ch') or a sub-group ('sg'), if the router of the TAP has it. */
  insReturn(kind: InsKind, n: number): InsReturn | undefined {
    return this.ret[kind][n - 1];
  }

  /**
   * Patches `flow` ('' for none) into INSERT return n: the ROUTER destination. What is routed there comes back in.
   *
   * Why: the INSERT RETURN screw of a module patches its return.
   */
  setReturn(kind: InsKind, n: number, flow: string): void {
    const r = this.insReturn(kind, n);
    if (!this.online || !r) return;
    r.inputs = flow ? [flow] : [];
    this.stamp++;
    this.emit();
    void fetch(`${DAEMON}/api/router`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ [`ins_${kind}`]: n, inputs: r.inputs }) })
      .then(() => this.pollReturns()).catch(() => {});
  }

  /** Gives GCA master `n` (M470G), or its defaults (0 dB, ON, no strips) before the first poll or on an older TAP. */
  gca(n: number): Gca {
    return this.s.gcas.find((g) => g.gca === n) ?? { gca: n, level_db: 0, on: true, strips: [] };
  }

  /** Gives sub-group `n`, or its defaults before the first poll. */
  group(n: number): Group {
    return this.s.groups.find((g) => g.group === n) ?? freshGroup(n);
  }

  /** Sends a change ({ch, …}, {ch, aux, …}, {group, …}, {group, aux, …} or {aux_master, …}) and shows it at once.
   *  Why: the face must not wait for the next poll. The body's type (FadersPost) comes from the Rust POST body (#22). */
  set(body: FadersPost): void {
    if (!this.online) return;
    const post = () => void fetch(`${DAEMON}/api/faders`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }).catch(() => {});
    if ('gca' in body && !('ch' in body)) {
      // a GCA master (M470G): {gca, level_db?, on?}
      const m = this.s.gcas.find((g) => g.gca === body.gca);
      if (!m) return; // A TAP without the GCA masters.
      { const { gca: _g, ...rest } = body; Object.assign(m, rest); }
      this.stamp++;
      post();
      return;
    }
    if ('aux_master' in body) {
      const m = this.s.aux_masters[body.aux_master - 1];
      if (!m) return; // A TAP without the M479 masters.
      { const { aux_master: _m, ...rest } = body; Object.assign(m, rest); }
      this.stamp++;
      post();
      return;
    }
    const c: { aux: Aux[] } | undefined = 'group' in body ? this.s.groups.find((x) => x.group === body.group) : this.s.channels.find((x) => x.ch === body.ch);
    // Send only what this TAP has. An older TAP (12 channels, no sub-groups) answers 500 to the rest, and a drag sends one each frame.
    if (!c) return;
    if ('aux' in body) {
      const { aux, ...rest } = body;
      const { ch: _c, group: _g, ...keys } = rest as typeof rest & { ch?: number; group?: number };
      Object.assign(c.aux[aux - 1], keys);
    } else Object.assign(c, body);
    this.stamp++;
    post();
  }
}

/** The one client of the console. */
export const faders = new FadersClient();
