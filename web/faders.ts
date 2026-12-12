/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The FADERS rack's client: the TAP does the mixing (Faders.WBSps.ca/rust, /api/faders). Sixteen mono M470F fader modules
 * (user, 2026-12-09: "so i think we need to make 16 mono channels and routers"; channel n = the placement's position n,
 * its name and level: placement.ts), and the eight M473 sub-groups of the SUMMING tab (summing.ts); each strip a fader, pan and CH ON onto MASTER 1 / 2, the six SUB buses (paired 1/2, 3/4, 5/6, the pan between)
 * and the four AUX sends (pre or post the fader). The TAP transmits MASTER, SUB 1-6 and AUX 1-4 as three flows.
 *
 * Polled ten times a second while the rack shows; a change is shown at once and sent, the next poll has the TAP's word.
 */

import { ShownTimer } from '../../src/modules/visible-loop';

const DAEMON = 'http://localhost:8467';

export interface Aux { level_db: number; pre: boolean; on?: boolean }
export interface FaderCh {
  ch: number; stereo: boolean; flow: string; label: string; level_db: number; pan: number; on: boolean;
  m1: boolean; m2: boolean; subs: boolean[]; aux: Aux[]; dbfs: number[]; solo?: boolean;
  /** the input SENSITIVITY trim, dB; the EQ and COMPRESSOR inserts in (filtId / compId) */
  sens_db?: number; filt?: boolean; comp?: boolean; filt_module?: string; comp_module?: string;
  /** the INSERT point (after the COMPRESSOR, before the fader): in, its send, its ROUTER return (INS CH n) and what
   *  comes back there ("" nothing) */
  ins?: boolean; ins_send?: string; ins_ret?: string; ins_label?: string;
  /** PUSH depth −1 closer … +1 away, PICK height (the field is still `pull`) −1 down … +1 up */
  push?: number; pull?: number;
}
export interface Bus { flow: string; dbfs: number[] }
/** an M473 sub-group: a flow of any width, its level and ON onto M1 / M2 (folded to stereo) and the four AUX */
export interface Group {
  group: number; flow: string; label: string; channels: number; level_db: number; on: boolean; m1: boolean; m2: boolean; aux: Aux[]; dbfs: number[];
  /** its EQ and COMPRESSOR (M462B.31 … / M466.31 …), then the INSERT point (send, ROUTER return INS SG n, what comes back) */
  filt?: boolean; comp?: boolean; filt_module?: string; comp_module?: string; ins?: boolean; ins_send?: string; ins_ret?: string; ins_label?: string;
}
/** an AUX master (M479) */
export interface AuxMaster { level_db: number; on: boolean }
/** An INSERT return: the ROUTER's destination INS CH n / INS SG n (the TAP's apps/router, out 13 … 44): what is routed
 *  there (`inputs`), and `channels` > 0 while its flow runs (no flow while nothing is routed) */
export interface InsReturn { flow: string; label: string; inputs: string[]; channels: number }
export type InsKind = 'ch' | 'sg';
export interface Faders { channels: FaderCh[]; groups: Group[]; aux_masters: AuxMaster[]; buses: { master: Bus; sub: Bus; aux: Bus }; error: string }

// 48 channels, six racks of eight (user, 2026-12-10: "I would like there to be 24 faders. 3 racks of 8"; 2026-12-12:
// "add channel 25-48 and their routers and channels accordingly. These are not placed. just wild user specific usages").
// A channel costs the TAP nothing until something is assigned to it.
export const CHANNELS = 48;
/** the channels a placement fills (25 … 48 are the user's own) */
export const PLACED = 24;
export const GROUPS = 8;
/** SUB 1-8 (user, 2026-12-06: "make 8 subs please") */
export const SUBS = 8;
/** SENS: the input trim, ±20 dB */
export const SENS_MIN = -20, SENS_MAX = 20;
/** The inserts, hard-wired over MXL (user, 2026-12-06: "through a compressor 1-9 accordingly", "the M4 Filters"):
 *  CH n → M404.n then M466.n (M404 / M466 for CH 1) */
const nth = (m: string, k: number) => (k === 1 ? m : `${m}.${k}`);
/** CH n's EQ, between the router and the fader (user, 2026-12-10): M462B.11 … .18 for CH 1-8, M462A.11 … .18 for 9-16,
 *  M462.11 … .18 for 17-24, then the same at .51 … .58 for 25-48 (the TAP's insert_module; console-inserts.ts draws them) */
export const filtId = (ch: number) => {
  const k = (ch - 1) % PLACED;
  return `${['M462B', 'M462A', 'M462'][Math.floor(k / 8)]}.${(ch > PLACED ? 51 : 11) + (k % 8)}`;
};
/** CH n's COMPRESSOR: M466, M466.2 … .24, then M466.51 … .74 for 25-48 (.31 … .48 are the sub-groups' and INTERCOM's) */
export const compId = (ch: number) => (ch > PLACED ? `M466.${50 + ch - PLACED}` : nth('M466', ch));
export const FADER_OFF = -80, FADER_MAX = 0, AUX_OFF = -60, AUX_MAX = 10;
/**
 * The P&G fader's taper (user, 2026-12-07: "0 at the top", the photograph of the console's fader): 0 at the top, then
 * attenuation 5 10 15 20 30 40 50 60 70 down to ∞ (off, FADER_OFF), each mark where the photograph's scale has it
 * (0 = bottom of travel, 1 = top). Ward-Beck Audio Tap Faders.WBSps.ca/rust FADER_RANGE is the same −80 … 0.
 */
export const FADER_TAPER: [number, number][] = [
  [0, 1], [-5, 0.8784], [-10, 0.7621], [-15, 0.6315], [-20, 0.517], [-30, 0.3918], [-40, 0.2683], [-50, 0.1556],
  [-60, 0.1002], [-70, 0.0465], [FADER_OFF, 0],
];
/** a level → where the cap sits, 0 bottom … 1 top */
export function faderPos(db: number): number {
  const v = Math.max(FADER_OFF, Math.min(FADER_MAX, db));
  for (let i = 1; i < FADER_TAPER.length; i++) {
    const [d0, p0] = FADER_TAPER[i - 1], [d1, p1] = FADER_TAPER[i];
    if (v >= d1) return p1 + ((v - d1) / (d0 - d1)) * (p0 - p1);
  }
  return 0;
}
/** where the cap sits → its level, to the half dB (the bottom is off) */
export function faderDb(pos: number): number {
  const p = Math.max(0, Math.min(1, pos));
  for (let i = 1; i < FADER_TAPER.length; i++) {
    const [d0, p0] = FADER_TAPER[i - 1], [d1, p1] = FADER_TAPER[i];
    if (p >= p1) return Math.round((d1 + ((p - p1) / (p0 - p1)) * (d0 - d1)) * 2) / 2;
  }
  return FADER_OFF;
}
/** the rack's own outputs: a channel may not take them */
export const OWN = ['wbs-faders-master', 'wbs-faders-sub', 'wbs-faders-aux'];

const freshCh = (ch: number): FaderCh => ({
  ch, stereo: false, flow: '', label: '', level_db: 0, pan: 0, on: true, m1: true, m2: true,
  subs: Array(SUBS).fill(false), aux: [0, 1, 2, 3].map(() => ({ level_db: AUX_OFF, pre: false })), dbfs: [],
});
const freshBus = (flow: string): Bus => ({ flow, dbfs: [] });
const freshGroup = (group: number): Group => ({
  group, flow: '', label: '', channels: 0, level_db: 0, on: true, m1: true, m2: true, aux: [0, 1, 2, 3].map(() => ({ level_db: AUX_OFF, pre: false, on: true })), dbfs: [],
});

class FadersClient {
  s: Faders = { channels: [], groups: [], aux_masters: [], buses: { master: freshBus(OWN[0]), sub: freshBus(OWN[1]), aux: freshBus(OWN[2]) }, error: '' };
  online = false;
  stamp = 0;
  private listeners = new Set<() => void>();
  private shape = '';
  private timer = new ShownTimer(100, () => void this.poll());
  private busy = false;
  /** the INSERT returns as the ROUTER has them (GET /api/router, once a second while the faders show) */
  ret: Record<InsKind, InsReturn[]> = { ch: [], sg: [] };
  private polls = 0;

  onChange(cb: () => void): void { this.listeners.add(cb); }
  private emit(): void { this.listeners.forEach((cb) => cb()); }
  watch(el: Element): void { this.timer.watch(el); }

  ch(n: number): FaderCh {
    return this.s.channels.find((c) => c.ch === n) ?? freshCh(n);
  }

  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const d = await (await fetch(`${DAEMON}/api/faders`, { cache: 'no-store' })).json();
      this.s = { channels: d.channels ?? [], groups: d.groups ?? [], aux_masters: d.aux_masters ?? [], buses: d.buses ?? this.s.buses, error: d.error ?? '' };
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
    // drawn again when anything but the meters (and the hand's own fader) changed
    const shape = JSON.stringify([[this.ret.ch, this.ret.sg].map((l) => l.map((r) => [r.inputs, r.channels > 0])),this.s.channels.map((c) => [c.flow, c.label, c.on, c.solo, c.filt, c.comp, c.ins, c.ins_label, c.m1, c.m2, c.subs, c.aux.map((a) => [a.pre, a.on])]),
      this.s.groups.map((g) => [g.flow, g.label, g.channels, g.ins, g.ins_label, g.on, g.m1, g.m2, g.aux.map((a) => [a.pre, a.on])]), this.s.aux_masters.map((a) => a.on), this.s.error]);
    if (shape !== this.shape) { this.shape = shape; this.emit(); }
  }

  /** the ROUTER's INSERT returns (an older TAP without them: none) */
  private async pollReturns(): Promise<void> {
    try {
      const d = await (await fetch(`${DAEMON}/api/router`, { cache: 'no-store' })).json();
      const outs: any[] = Array.isArray(d?.outputs) ? d.outputs : [];
      const of = (k: string) => outs.filter((o) => o?.kind === k).sort((a, b) => a.n - b.n)
        .map((o) => ({ flow: String(o.flow ?? ''), label: String(o.label ?? ''), inputs: Array.isArray(o.inputs) ? o.inputs.map(String) : [], channels: +o.channels || 0 }));
      this.ret = { ch: of('ins_ch'), sg: of('ins_sg') };
    } catch { /* the router answers with the rest */ }
  }

  /** INSERT return n of a strip ('ch') or sub-group ('sg'), if the TAP's router has it */
  insReturn(kind: InsKind, n: number): InsReturn | undefined {
    return this.ret[kind][n - 1];
  }

  /** Patch `flow` ('' none) into INSERT return n: the ROUTER's destination, whatever is routed there comes back in */
  setReturn(kind: InsKind, n: number, flow: string): void {
    const r = this.insReturn(kind, n);
    if (!this.online || !r) return;
    r.inputs = flow ? [flow] : [];
    this.stamp++;
    this.emit();
    void fetch(`${DAEMON}/api/router`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ [`ins_${kind}`]: n, inputs: r.inputs }) })
      .then(() => this.pollReturns()).catch(() => {});
  }

  group(n: number): Group {
    return this.s.groups.find((g) => g.group === n) ?? freshGroup(n);
  }

  /** Send a change ({ch, …}, {ch, aux, …}, {group, …} or {group, aux, …}); shown at once. */
  set(body: Record<string, unknown>): void {
    if (!this.online) return;
    if (body.aux_master !== undefined) {
      const m = this.s.aux_masters[(body.aux_master as number) - 1];
      if (!m) return; // a TAP without the M479 masters
      { const { aux_master: _m, ...rest } = body; Object.assign(m, rest); }
      this.stamp++;
      void fetch(`${DAEMON}/api/faders`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }).catch(() => {});
      return;
    }
    const c: { aux: Aux[] } | undefined = body.group !== undefined ? this.s.groups.find((x) => x.group === body.group) : this.s.channels.find((x) => x.ch === body.ch);
    // only what this TAP has: an older TAP (12 channels, no sub-groups) answers 500 to the rest, a drag sends one a frame
    if (!c) return;
    {
      if (typeof body.aux === 'number') {
        const { ch: _c, group: _g, aux: _a, ...rest } = body;
        Object.assign(c.aux[(body.aux as number) - 1], rest);
      } else Object.assign(c, body);
    }
    this.stamp++;
    void fetch(`${DAEMON}/api/faders`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
      .catch(() => {});
  }
}

export const faders = new FadersClient();
