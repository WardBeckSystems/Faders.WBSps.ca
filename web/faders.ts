/*! Copyright (c) 2016 Tony Kuzub. All rights reserved. Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Distribution and reuse, in part or in any form, is strictly frowned upon; usage and permissions: 1@like.audio */
/**
 * The FADERS rack's client: the TAP does the mixing (Faders.WBSps.ca/rust, /api/faders). Ten M470F fader modules, 1-8 mono,
 * 9-12 stereo (ST 11, ST 12: user, 2026-12-06 "and ST 11 and ST12"); each a fader, pan and CH ON onto MASTER 1 / 2, the six SUB buses (paired 1/2, 3/4, 5/6, the pan between)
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
  /** the input SENSITIVITY trim, dB; the FILTER and COMPRESSOR inserts in (filtId / compId) */
  sens_db?: number; filt?: boolean; comp?: boolean;
}
export interface Bus { flow: string; dbfs: number[] }
export interface Faders { channels: FaderCh[]; buses: { master: Bus; sub: Bus; aux: Bus }; error: string }

export const CHANNELS = 12;
/** SUB 1-8 (user, 2026-12-06: "make 8 subs please") */
export const SUBS = 8;
/** SENS: the input trim, ±20 dB */
export const SENS_MIN = -20, SENS_MAX = 20;
/** The inserts, hard-wired over MXL (user, 2026-12-06: "through a compressor 1-9 accordingly", "the M4 Filters"):
 *  CH 1-8 → M404 … M404.8 then M466 … M466.8; ST 9-12 → M464 … M464.4, M406B … M406B.4 */
const nth = (m: string, k: number) => (k === 1 ? m : `${m}.${k}`);
export const filtId = (ch: number) => (ch <= 8 ? nth('M404', ch) : nth('M464', ch - 8));
export const compId = (ch: number) => (ch <= 8 ? nth('M466', ch) : nth('M406B', ch - 8));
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
  ch, stereo: ch > 8, flow: '', label: '', level_db: 0, pan: 0, on: true, m1: true, m2: true,
  subs: Array(SUBS).fill(false), aux: [0, 1, 2, 3].map(() => ({ level_db: AUX_OFF, pre: false })), dbfs: [],
});
const freshBus = (flow: string): Bus => ({ flow, dbfs: [] });

class FadersClient {
  s: Faders = { channels: [], buses: { master: freshBus(OWN[0]), sub: freshBus(OWN[1]), aux: freshBus(OWN[2]) }, error: '' };
  online = false;
  stamp = 0;
  private listeners = new Set<() => void>();
  private shape = '';
  private timer = new ShownTimer(100, () => void this.poll());
  private busy = false;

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
      this.s = { channels: d.channels ?? [], buses: d.buses ?? this.s.buses, error: d.error ?? '' };
      this.online = true;
      this.stamp++;
    } catch {
      if (this.online) { this.online = false; this.stamp++; this.shape = ''; this.emit(); }
      else if (!this.shape) { this.shape = 'off'; this.emit(); }
      return;
    } finally {
      this.busy = false;
    }
    // drawn again when anything but the meters (and the hand's own fader) changed
    const shape = JSON.stringify([this.s.channels.map((c) => [c.flow, c.label, c.on, c.solo, c.filt, c.comp, c.m1, c.m2, c.subs, c.aux.map((a) => [a.pre, a.on])]), this.s.error]);
    if (shape !== this.shape) { this.shape = shape; this.emit(); }
  }

  /** Send a change ({ch, …} or {ch, aux, …}); shown at once. */
  set(body: Record<string, unknown>): void {
    if (!this.online) return;
    const c = this.s.channels.find((x) => x.ch === body.ch);
    if (c) {
      if (typeof body.aux === 'number') {
        const { ch: _c, aux: _a, ...rest } = body;
        Object.assign(c.aux[(body.aux as number) - 1], rest);
      } else Object.assign(c, body);
    }
    this.stamp++;
    void fetch(`${DAEMON}/api/faders`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
      .catch(() => {});
  }
}

export const faders = new FadersClient();
