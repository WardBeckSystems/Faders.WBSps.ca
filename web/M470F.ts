/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * M470F fader module (user, 2026-12-06: "a rack of faders from the AMS81 … those should be called M470F for fader",
 * "each should have two pages", "input routing this should be the auxes from the M470A and the sub masters of the
 * M470C and the stereo faders"). The M470 input modules of 1977|10 carried no fader of their own: the P&G fader sat in
 * the console's fader panel. Here a module each, two pages:
 *
 *   FADER   the red input selector (the source, any MXL flow), PAN, the AMS-81's P&G fader with the channel's meter
 *           bar beside it, CH ON
 *   ROUTE   the M470C's assigns: MASTER 1 · 2 and SUB 1 … 6 (the pan between the pairs), and the M470A's four AUX
 *           sends, each a PRE key (lit: before the fader) and its level
 *
 * The key at the foot turns the page. 9 … 12 are stereo (ST): a pair, the pan their balance.
 */

import { stripBars, stripVu } from './strip-meter';
import { ELMA_KNOB } from '../../WebRouter/src/ams81';
import { PG_CAP, pgCapAttr } from '../../src/modules/pg-fader';
import { racks } from '../../src/audio/engine/racks';
import { flowOptions } from '../../src/modules/flow-options';
import { maskingTape, tapeStore } from '../../src/modules/masking-tape';
import { micTape } from './mic-panel';
import { rxScrew, rxSlotOpen, rxScrewClick } from '../../src/modules/insert-rack';
import { placement, placementLive } from '../../src/modules/venue/current';
import { faders, OWN, PLACED, FADER_OFF, faderPos, AUX_OFF, AUX_MAX, type FaderCh, type InsKind, SUBS, SENS_MIN, SENS_MAX } from './faders';

/** the placement, if channel n is one of its (25 … 48 are the user's own, never placed: user, 2026-12-12) */
export const placedLive = (n: number) => (n <= PLACED ? placementLive() : null);
export const placed = (n: number) => (n <= PLACED ? placement() : null);
/** Channel n's level as the fader shows it: the placement's position n (−60 off … +10, the fader's top 0), else the
 *  channel's own (user, 2026-12-09: "these channels should reflect the placement names", "and the levels") */
export function levelOf(c: FaderCh): number {
  const p = placedLive(c.ch);
  if (!p) return c.level_db;
  const v = p.level(c.ch);
  return v <= -60 ? FADER_OFF : Math.min(0, v);
}
/** PAN and PUSH as the placement's position n stands (x; its depth closer … away as −1 … +1), else the channel's own */
export function panOf(c: FaderCh): number {
  const p = placedLive(c.ch);
  return p ? Math.max(-1, Math.min(1, p.xy(c.ch)[0])) : c.pan;
}
/** PICK as the placement's position n stands (its height, the 3D STAGE), else the channel's own */
export function pullOf(c: FaderCh): number {
  const p = placedLive(c.ch);
  // the knob turned past half way brings it down (user, 2026-12-09: "when past 50 % pull it should then start coming
  // downwards instead of upwards"): the knob is the height turned over, left of centre up, right of it down
  return p?.z ? -p.z(c.ch) : c.pull ?? 0;
}

export function pushOf(c: FaderCh): number {
  const p = placedLive(c.ch);
  if (!p) return c.push ?? 0;
  const [far, near] = p.depth, y = p.xy(c.ch)[1];
  return Math.max(-1, Math.min(1, 1 - (2 * (y - far)) / (near - far)));
}
/** a PUSH (−1 closer … +1 away: pushed away; user, 2026-12-09 "push away", "closer and away") → the placement's depth */
export const depthOf = (push: number): number | null => {
  const p = placement();
  return p ? p.depth[0] + ((1 - push) / 2) * (p.depth[1] - p.depth[0]) : null;
};
const knob = (c: FaderCh, k: string, v: number, min: number, max: number, rot: number, label: string, title: string) =>
  `<div class="mf-pan-col"><div class="wr-pan mf-pan" style="--rot:${rot}deg">${ELMA_KNOB}
      <input type="range" class="wr-mix-pan" data-mf="${k}" min="${min}" max="${max}" step="0.05" value="${v}" aria-label="${esc(`${c.ch} ${label}`)}" title="${esc(title)}"${faders.online ? '' : ' disabled'}></div>
    <span class="mf-lbl">${label}</span></div>`;

/** Channel n's name: the placement's position n, else CH n */
export const chName = (n: number): string => placed(n)?.name(n) || `CH ${n}`;

export const esc = (v: unknown): string => String(v ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]!));
export const pgPos = faderPos;
/** an AUX level → the knob's turn, −135° … +135° */
export const sensRot = (v: number) => ((Math.max(SENS_MIN, Math.min(SENS_MAX, v)) - SENS_MIN) / (SENS_MAX - SENS_MIN)) * 270 - 135;
export const auxRot = (v: number) => ((Math.max(AUX_OFF, Math.min(AUX_MAX, v)) - AUX_OFF) / (AUX_MAX - AUX_OFF)) * 270 - 135;
export const dB = (v: number, off: number) => (v <= off ? 'OFF' : `${v > 0 ? '+' : ''}${v.toFixed(1)} dB`);

/**
 * The M470F's fader, redrawn from the console's own (user, 2026-12-07: "the fader needs to really be redone … the fader
 * cap is wrong sized", with a photograph of the P&G fader and a drawing of it): a long black slot, the scale beside it,
 * and the black cap, ribbed across, bright at each end where it rounds over, its white line across the middle. The cap
 * is 0.64 as wide as it is tall, and its line sits on the mark: 0 at the top, ∞ (off) at the bottom (faders.ts FADER_TAPER).
 */
const MF_MARKS: [number, string][] = [0, -5, -10, -15, -20, -30, -40, -50, -60, -70].map((d) => [d, String(-d)] as [number, string]).concat([[FADER_OFF, '∞']]);
export const MF_SCALE = `<span class="pgf-scale" aria-hidden="true">${MF_MARKS.map(([db, t]) => `<b style="--at:${pgPos(db)}"${t === '∞' ? ' class="pgf-inf"' : ''}>${t}</b>`).join('')}</span>`;
/** A red input selector: any MXL flow but the rack's own outputs. */
function pick(c: FaderCh): string {
  // never the rack's own outputs (MASTER, SUB, AUX, each SUB / AUX summing output, the insert sends)
  const { attr, opts } = flowOptions('faders-ch', (f) => OWN.includes(f.id) || f.id.startsWith('wbs-faders-'), c.flow, { title: (f) => `${f.domain} · ${f.channels} ch · ${f.id}` });
  const lost = c.flow && !racks.flows.some((f) => f.id === c.flow) ? `<option value="${esc(c.flow)}" selected>${esc(c.label || c.flow)}</option>` : '';
  const name = c.stereo ? `ST ${c.ch}` : chName(c.ch);
  return `<select class="ir-rx-pick mf-pick"${attr} data-mf-ch="${c.ch}" data-dm-cols="8" data-dm-rows="2" aria-label="${esc(`${name} source`)}"${faders.online ? '' : ' disabled title="Start the Ward-Beck Audio Tap: it does the mixing"'}><option value="">${faders.online ? `${name} —` : 'no TAP'}</option>${lost}${opts}</select>`;
}

export const key = (attrs: string, lit: boolean, colour: string, label: string, title: string) =>
  `<button type="button" class="mf-key ir-led ir-led-sq ir-led-${colour}${lit ? ' lit' : ''}" ${attrs} aria-pressed="${lit}" title="${esc(title)}"${faders.online ? '' : ' disabled'}><b>${label}</b></button>`;

/** The channel's meter (strip-meter.ts): the AMS-81's bars, a bar per channel (stereo two), or in the .ca themes the
 *  vertical VU; driven from the TAP's levels (index.ts StripMeters) */
const meterOf = (c: FaderCh, cls: string) => stripBars(c.stereo ? 2 : 1, cls) + stripVu();

/** CH ON: beside the knob on the fader page (the M470R has none) */
const chOn = (c: FaderCh) => `<button type="button" class="wr-chon${c.on ? ' lit' : ''}" data-mf-key="on" aria-pressed="${c.on}" title="CH ON"${faders.online ? '' : ' disabled'}><span>CH ON</span></button>`;

function faderPage(c: FaderCh): string {
  return `<div class="mf-page mf-fader-page">
    ${pick(c)}
    <!-- CH ON to the left of the BAL / PAN knob, the knob still centred (user, 2026-12-08: "CH ON should be beside to
         the left of the BAL knob on the 470F") -->
    <div class="mf-pan-row">
    <!-- SOLO beside CH ON (user, 2026-12-09: "move solo beside ch on") -->
    <div class="mf-on-solo">${chOn(c)}${key('data-mf-key="solo"', !!c.solo, 'amber', 'SOLO', 'SOLO: while any channel is soloed, the masters and subs carry only the soloed ones')}</div>
    <!-- three knobs (user, 2026-12-09: "pan is left to right.... we need push that is depth far and near then LIFT this
         is height of the sound", "3 knobs", "PAN PUSH and not lift PULL", "and pull up and pull down", "push away", "closer and
         away"): PAN and PUSH where the placement's position n stands, PICK its height (was PULL, 2026-12-10) -->
    <div class="mf-knobs3">
    ${knob(c, 'pan', panOf(c), -1, 1, panOf(c) * 135, c.stereo ? 'BAL' : 'PAN', 'PAN: left … right (double-click: centre)')}
    ${knob(c, 'push', pushOf(c), -1, 1, pushOf(c) * 135, 'PUSH', 'PUSH: closer … away (double-click: centre)')}
    ${knob(c, 'pull', pullOf(c), -1, 1, pullOf(c) * 135, 'PICK', 'PICK: the height of the sound, left: pulled up off the floor, past half way: down (double-click: level)')}
    </div>
    </div>
    <div class="mf-fm" data-strip-meter="${c.ch}">
      <div class="pgf mf-pg" style="--pos:${pgPos(levelOf(c))}">${MF_SCALE}${MF_SCALE.replace('class="pgf-scale"', 'class="pgf-scale pgf-scale-r"')}<i class="pgf-slot" aria-hidden="true"></i>${PG_CAP}
        <input type="range" class="pgf-range" data-mf="lvl" min="0" max="1" step="0.001" value="${pgPos(levelOf(c)).toFixed(3)}" aria-label="${esc(`${c.ch} level`)}" title="${esc(`Level ${dB(levelOf(c), FADER_OFF)} (bottom = off; double-click: 0 dB, the top)`)}"${faders.online ? '' : ' disabled'}></div>
      ${meterOf(c, 'mf-bars')}
    </div>
  </div>`;
}

/** A wink key with its name on the lens, in place of a lamp key (user, 2026-12-10: "all these switches need to be
 *  winky"): INS, MIC, each AUX's ON and PRE / PST. The name is silkscreened on the shutter, bright when it opens. */
export const winkKey = (attrs: string, lit: boolean, colour: 'red' | 'green' | 'amber', label: string, title: string) =>
  wink(attrs, lit, title, colour === 'red' ? true : colour === 'green' ? 'green' : false)
    .replace('class="mf-wink', `class="mf-wink mf-wink-key${colour === 'amber' ? ' mf-wink-amber' : ''}`)
    .replace('<span class="mf-lens"></span>', `<span class="mf-lens"><b>${label}</b></span>`);

/** A wink key (the XTM-4's INPUT SELECTOR keys): shuttered dark, open green with its name when on */
/* As the M470A's (user, 2026-12-06: "look again at the M470A", "rectangle buttons", "M1 M2 are silk screen outside",
   "S1 2 3 4 5 are yellow tall and they wink left to right"): tall keys, their names silkscreened beside them, odd on
   the left, even on the right; the shutter's two halves part left and right, yellow under them */
export const wink = (attrs: string, lit: boolean, title: string, red: boolean | 'green' = false) =>
  `<button type="button" class="mf-wink${red === 'green' ? ' mf-wink-green' : red ? ' mf-wink-red' : ''}${lit ? ' lit' : ''}" ${attrs} aria-pressed="${lit}" title="${esc(title)}"${faders.online ? '' : ' disabled'}><span class="mf-lens"></span></button>`;
export const winkRow = (l: string, a: string, b: string, r: string) => `<span class="mf-silk">${l}</span>${a}${b}<span class="mf-silk">${r}</span>`;

/* The ROUTE page, laid out as the M520's (user, 2026-12-06: "look at the M470A", "the WINK buttons are needed",
   "for the pre and the On button look at the M520 how the aux is done", "master is M1 and M2", "make 8 subs"):
   M1 · M2 and SUB 1-8 as butted wink keys, then AUX 1 … 4 stacked top down, each an ON key over a PRE / PST key left of
   its level knob. */
function routePage(c: FaderCh): string {
  const sub = Array.from({ length: SUBS }, (_, i) => !!c.subs[i]);
  const sw = (i: number) => wink(`data-mf-key="sub${i + 1}"`, sub[i], `SUB ${i + 1}`);
  // the highest pair on top, as the M470A's 3 · 4 over 1 · 2
  const subs = Array.from({ length: SUBS / 2 }, (_, p) => SUBS / 2 - 1 - p).map((p) => winkRow(String(2 * p + 1), sw(2 * p), sw(2 * p + 1), String(2 * p + 2))).join('');
  const aux = c.aux.map((a, i) => `<div class="mf-aux">
      ${winkKey(`data-mf-key="aon${i + 1}"`, a.on !== false, 'green', 'ON', `AUX ${i + 1} ON`)}
      ${winkKey(`data-mf-key="pre${i + 1}"`, a.pre, 'amber', a.pre ? 'PRE' : 'PST', `AUX ${i + 1}: PRE (lit) before the fader, PST after it`)}
      <div class="wr-pan mf-auxknob" style="--rot:${auxRot(a.level_db)}deg">${ELMA_KNOB}
        <input type="range" class="wr-mix-pan" data-mf="aux${i + 1}" min="${AUX_OFF}" max="${AUX_MAX}" step="0.5" value="${a.level_db}" aria-label="${esc(`AUX ${i + 1} send`)}" title="${esc(`AUX ${i + 1} ${dB(a.level_db, AUX_OFF)}`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl">AUX ${i + 1}</span>
    </div>`).join(''); // stacked 1 2 3 4, top down (user, 2026-12-09: "the aux should be stack 1 2 3 4")
  return `<div class="mf-page mf-route-page">
    <!-- the channel's meter, vertical, right beside its routing (user, 2026-12-08) -->
    <div class="mf-route-top" data-strip-meter="${c.ch}">
      <div class="mf-route-keys">
        <div class="mf-winks">${winkRow('M1', wink('data-mf-key="m1"', c.m1, 'MASTER 1 (left)', true), wink('data-mf-key="m2"', c.m2, 'MASTER 2 (right)', 'green'), 'M2')}</div>
        <div class="mf-winks mf-subs">${subs}</div>
      </div>
      ${meterOf(c, 'mf-bars mf-route-bars')}
    </div>
    <!-- SENS, the input trim (user, 2026-12-06: "we need a sensitivity knob here"; the M470A's SENS) -->
    <div class="mf-sens-row">
    <div class="mf-sens">
      <div class="wr-pan mf-auxknob" style="--rot:${sensRot(c.sens_db ?? 0)}deg">${ELMA_KNOB}
        <input type="range" class="wr-mix-pan" data-mf="sens" min="${SENS_MIN}" max="${SENS_MAX}" step="0.5" value="${c.sens_db ?? 0}" aria-label="${esc(`${c.ch} sensitivity`)}" title="${esc(`SENS ${(c.sens_db ?? 0) > 0 ? '+' : ''}${(c.sens_db ?? 0).toFixed(1)} dB (double-click: 0)`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl">SENS</span>
    </div>
    <!-- TRANSDUCER beside SENS (user, 2026-12-09: "beside the sens should be a button called Transducer, this should load the
         microphone selector from the data list"): opens this channel's microphone (mic-panel.ts), as holding the model number does -->
    ${insKey(c, `INS CH ${c.ch}`)}
    <div class="mf-sens mf-xdcr">
      ${winkKey('data-mf-key="mic"', false, 'amber', 'MIC', 'TRANSDUCER: pick this channel\'s microphone (maker, model, type, pattern) from the microphone list').replace(' disabled', '')}
      <span class="mf-lbl">TRANSDUCER</span>
    </div>
    </div>
    <div class="mf-auxes">${aux}</div>
  </div>`;
}

/** The INSERT key (user, 2026-12-10: "each M470A needs this patchable thing as well"): lit when in. The return is
 *  patched in the INPUTS router (its INS CH n / INS SG n destination: "whatever you route there comes back in"), so
 *  the key alone; its tooltip names the send and the destination. */
export function insKey(c: { ins?: boolean; ins_send?: string; ins_ret?: string; ins_label?: string }, dest = ''): string {
  const back = c.ins_label ? `back: ${c.ins_label}` : `nothing routed to ${dest || 'its INS destination'}: dry`;
  const title = `INSERT (after EQ and COMPRESSOR, before the fader): sends ${c.ins_send ?? ''} · returns from the INPUTS router's ${dest}${c.ins ? ` · ${back}` : ''}`;
  return `<div class="mf-sens mf-xdcr mf-ins">
      ${winkKey('data-mf-key="ins"', !!c.ins, 'red', 'INS', title)}
      <span class="mf-lbl">INSERT</span>
    </div>`;
}

/**
 * The INSERT RETURN hidden in the module's bottom screw (user, 2026-12-10: "they should be shown on the screen in the
 * bottom screw inputs"), as the insert racks' receivers (src/modules/insert-rack.ts rxScrew): a click on the screw
 * opens it over the module's foot. Its red selector is the ROUTER's destination INS CH n / INS SG n (what the INPUTS
 * router can route there; "—" none): picked, it is routed there and comes back in. Under it the send and what comes
 * back. The screw glows while a return is routed and running, red while INS is in and nothing comes back.
 */
export function insRx(kind: InsKind, n: number, c: { ins?: boolean; ins_send?: string; ins_label?: string }): { cls: string; html: string } {
  const id = `faders.${kind}.${n}`, dest = `INS ${kind === 'ch' ? 'CH' : 'SG'} ${n}`;
  const r = faders.insReturn(kind, n);
  const send = c.ins_send || `wbs-faders-${kind === 'ch' ? '' : 'g'}ins-${n}`;
  const cur = r?.inputs[0] ?? '';
  const live = !!r && r.inputs.length > 0 && r.channels > 0;
  const err = !!c.ins && !live;
  // anything the router may take (never its own outputs, wbs-router-*)
  const { attr, opts } = flowOptions('faders-insret', (f) => f.id.startsWith('wbs-router-'), cur);
  const lost = cur && !racks.flows.some((f) => f.id === cur) ? `<option value="${esc(cur)}" selected>${esc(cur)}</option>` : '';
  const ok = faders.online && !!r;
  const back = !c.ins ? 'INS out' : c.ins_label && live ? `◀ ${c.ins_label}` : 'dry: nothing comes back';
  const said = !faders.online ? 'needs the Ward-Beck Audio Tap' : !r ? 'this TAP\'s router has no insert returns' : cur ? `${dest} ◀ ${cur}` : `${dest}: nothing routed`;
  const screw = rxScrew(id, `INSERT RETURN ${said}`, err).replace('class="ir-rx-screw', `class="ir-rx-screw${live ? ' ir-rx-live' : ''}`);
  return {
    cls: ` ir-slot${rxSlotOpen(id)}`,
    html: `<div class="wbs-mod-grp ir-rx mf-ins-rx" data-title="INSERT RETURN">
      <select class="ir-rx-pick mf-pick"${ok ? attr : ''} data-mf-insret="${kind}:${n}" data-dm-cols="8" data-dm-rows="2" aria-label="${esc(`${dest}: the INSERT return`)}" title="${esc(`${dest}: routed here, it comes back into the INSERT`)}"${ok ? '' : ' disabled'}><option value="">${ok ? `${dest} —` : faders.online ? 'no RETURNS' : 'no TAP'}</option>${lost}${ok ? opts : ''}</select>
      <div class="ir-tx" title="${esc(`sends ${send}`)}">▶ ${esc(send)}</div>
      <div class="ir-tx${err ? ' ir-tx-err' : ''}">${esc(back)}</div>
    </div>${screw}`,
  };
}

/** the screws and their selectors, wherever an M470F / M470R / M473 is drawn (one listener for the page) */
if (typeof document !== 'undefined') {
  document.addEventListener('click', (e) => {
    if ((e.target as HTMLElement).closest?.('.mf-mod [data-ir-rx-screw]')) rxScrewClick(e);
  });
  document.addEventListener('change', (e) => {
    const t = (e.target as HTMLElement).closest?.<HTMLSelectElement>('select[data-mf-insret]');
    if (!t) return;
    const [kind, n] = t.dataset.mfInsret!.split(':');
    faders.setReturn(kind as InsKind, +n, t.value);
  });
}

/** One M470F; `route`: the ROUTE page showing. */
/** The channels' names on their tapes, kept in this browser (both FADERS racks share them); the names given before
 *  the tape (xtm.faders.names) carried over. */
export const names = (() => {
  const t = tapeStore('xtm.faders');
  if (!Object.keys(t.text).length) {
    try { Object.assign(t.text, JSON.parse(localStorage.getItem('xtm.faders.names') || '{}')); } catch { /* none */ }
  }
  return t;
})();

/**
 * The tapes stacked on a channel (user, 2026-12-10: "i changed the router name so the masking tape should go to a new
 * tape", "another piece of masking tape goes OVER the old one", "with a little bit of the old one there so the user can
 * go backward to the last source", "then on the right side is the new source", "so a user can stack inputs"): a new
 * source puts a fresh tape over the old, the old ones showing a strip each on the left; a strip clicked goes back to its
 * source. UNSTACK in the label maker peels them off. Newest last; kept in this browser (xtm.faders.tapestack).
 */
export interface StackedTape { flow: string; label: string; text?: string; col?: string; ink?: string }
const STACK_KEY = 'xtm.faders.tapestack', FLOW_KEY = 'xtm.faders.tapeflow';
/** the most tapes kept under one */
export const STACK_MAX = 4;
const readJson = <T,>(k: string): Record<string, T> => { try { return JSON.parse(localStorage.getItem(k) || '{}') ?? {}; } catch { return {}; } };
const writeJson = (k: string, v: unknown) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* private window */ } };
export const tapeStack = (n: number): StackedTape[] => readJson<StackedTape[]>(STACK_KEY)[String(n)] ?? [];
export function setTapeStack(n: number, s: StackedTape[]): void {
  const all = readJson<StackedTape[]>(STACK_KEY);
  if (s.length) all[String(n)] = s.slice(-STACK_MAX); else delete all[String(n)];
  writeJson(STACK_KEY, all);
}
/** Channel `c`'s source seen now: a new one stacks a fresh tape over the old (written with the source's name), one
 *  already in the stack comes back to the top. True: the tapes changed. */
export function stackSource(c: FaderCh): boolean {
  const k = String(c.ch), flows = readJson<{ flow: string; label: string }>(FLOW_KEY), was = flows[k];
  if (was && was.flow === c.flow) return false;
  flows[k] = { flow: c.flow, label: c.label };
  writeJson(FLOW_KEY, flows);
  if (!was) return false; // the first seen: nothing to stack over
  const stack = tapeStack(c.ch);
  stack.push({ flow: was.flow, label: was.label, text: names.text[k], col: names.col[k], ink: names.ink[k] });
  const back = stack.findIndex((t) => t.flow === c.flow && t !== stack[stack.length - 1]);
  if (back >= 0) {
    const [t] = stack.splice(back, 1);
    if (t.text) names.text[k] = t.text; else delete names.text[k];
    if (t.col) names.col[k] = t.col; else delete names.col[k];
    if (t.ink) names.ink[k] = t.ink; else delete names.ink[k];
  } else {
    // the new tape: the new source's name on it (the upstream thing that feeds it)
    const say = (c.label || c.flow).toUpperCase().slice(0, 16);
    if (say) names.text[k] = say; else delete names.text[k];
    delete names.col[k];
    delete names.ink[k];
  }
  names.save();
  setTapeStack(c.ch, stack);
  return true;
}
/** the old tapes' strips on the left (oldest furthest), then the top tape */
function stackedTapes(n: number, name: string): string {
  const under = tapeStack(n).slice(-STACK_MAX), k = under.length;
  const strips = under.map((t, i) => {
    const one = { text: { u: t.text || t.label || '' }, col: { u: t.col ?? '' }, ink: { u: t.ink ?? '' }, save() {} };
    return `<button type="button" class="mf-back" data-mf-back="${n}" data-mf-back-flow="${esc(t.flow)}" style="left:${i * 12}px" title="${esc(`BACK: ${t.label || t.flow || 'nothing'}`)}">${
      maskingTape(one, 'u', '', { cls: 'mf-name mf-under', seed: `${n}.${t.flow}` }).replace(/ data-mtape="[^"]*"| role="button"| tabindex="0"| title="[^"]*"/g, '')}</button>`;
  }).join('');
  return `<div class="mf-tapes" style="--under:${k}">${strips}${maskingTape(names, String(n), name, { cls: 'mf-name', attrs: ` data-mf-name="${n}"` })}${micTape(n)}</div>`;
}

export function m470fHtml(n: number, route: boolean): string {
  const c = faders.ch(n);
  const name = c.stereo ? `ST ${n}` : chName(n);
  const rx = insRx('ch', n, c);
  return `<section class="wbs-mod mf-mod${route ? ' mf-route' : ''}${faders.online ? '' : ' ir-idle'}${rx.cls}" data-mf-mod="${n}"${n > 1 && n % 8 === 1 ? ' data-rack-break="rack"' : ''} aria-label="${esc(`${route ? 'M470R assignment' : 'M470F fader'} ${name}`)}">
    <!-- M470F the fader, M470R its routing page (user, 2026-12-06: "M470F … f Fader", "then the M470R") -->
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i>${route ? '<span data-hold="600" tabindex="0" role="button" title="HOLD: MICROPHONE" aria-label="M470R microphone">M470R</span>' : '<span>M470F</span>'}</div>
    ${route ? routePage(c) : faderPage(c).replace('class="pgf mf-pg"', `class="pgf mf-pg"${pgCapAttr(names.col[String(n)])}`)}
    <!-- the channel's name, the user's to give (user, 2026-12-06: "yellow channel name here"; 2026-12-07: "this yellow
         should be a masking tape"; "two lines and a bit wider"): written, coloured or drawn on (src/modules/masking-tape.ts);
         no FLT / COMP keys above it (user, 2026-12-07: "get rid of filter and compresor") -->
    <div class="mf-foot-keys mf-foot-route">
      <button type="button" class="mf-turn" data-mf-key="page" title="${route ? 'FADER page' : 'ROUTE page: MASTER, SUB, AUX'}">${route ? 'FADER' : 'ROUTE'}</button>
      <!-- the triangle (user, 2026-12-10: "fader and EQ on the router... router and fader on the eq and router and eq
           buttons on the fader", "it is a triangle now"): EQ opens this channel's EQ rack in this rack's place -->
      <button type="button" class="mf-turn mf-eq" data-mf-key="eq" title="EQ: this channel's equalizer (CONSOLE EQ)">EQ</button>
    </div>
    <!-- the tape at the foot (user, 2026-12-09: "masking down") -->
    ${stackedTapes(n, name)}
    <div class="wbs-mod-does">${route ? 'ASSIGNMENT' : 'FADER'}</div><!-- the M470R is an assignment module (user, 2026-12-09) -->
    <!-- the rack and channel ID, at the foot's bottom left (user, 2026-12-09: "it should show the instance of the channel so
         1-12 in the bottom left corner", "they each need a rack and channel ID"): the FADERS rack, channel 1 … 12 -->
    <div class="mod-id" aria-hidden="true">FDR1·${n}</div>
    ${rx.html}
  </section>`;
}
