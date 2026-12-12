/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M470R's microphone (user, 2026-12-06: "on the M470R a microphone editor when the M470R is opened up",
 * "inside I want to see the mic type", "and I want to see the maker and model", "all of these microphones from
 * like.audio … to be referenced and available"). Hold the M470R's model number: the module goes to rack position 1
 * and the rest of the rack is its insides, as a module's deep settings are (src/modules/deep-panel.ts):
 *
 *   MIC (5)   the mic drawn in silk screen with its polar pattern laid over it, from the Microphones.Like.audio
 *             submodule's drawings (drawings/render.js: body + pattern)
 *   SET (4)   MAKER and MODEL (BACK / NEXT rings, a click on the screen lists them all), its TYPE, its PATTERN
 *             (a ring of the mic's own patterns when it has more than one)
 *
 * The catalogue is public/microphones.json (tools/build-mics.mjs from the submodule's Research/microphones.json),
 * fetched the first time a mic panel opens. A channel's mic is kept in this browser, like its name.
 */

import { stepHtml, paintStep, stepScreenClick, type StepOpt } from '../../src/views/xtm/lib/dot-step';
import { pcbOf } from '../../src/modules/deep-panel';
import { gooseneckSvg, paintNeck, sagNeck, grabNeck } from './gooseneck';
// @ts-expect-error the drawings' renderer is plain JS (an ES module with no types)
import { renderPatterns } from '../../Microphones.Like.audio/drawings/render.js';

const BODIES = import.meta.glob('../../Microphones.Like.audio/drawings/body/*.svg', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const PATTERNS = import.meta.glob('../../Microphones.Like.audio/drawings/pattern/*.svg', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const svgOf = (set: Record<string, string>, name: string) => Object.entries(set).find(([p]) => p.endsWith(`/${name}.svg`))?.[1];

/** One microphone: maker, model, type (DYNAMIC, CONDENSER …), tube, its drawing and its patterns. */
export interface Mic { maker: string; model: string; type: string; tube: boolean; body: string; patterns: string[] }
interface Catalogue { makers: string[]; mics: [maker: number, model: string, type: string, tube: 0 | 1, body: string, patterns: string[]][] }

let cat: Mic[] | null = null;
let loading: Promise<void> | null = null;
/** The catalogue, fetched once; `then` when it is in. */
export function loadMics(then: () => void): void {
  if (cat) return;
  loading ??= fetch(`${import.meta.env.BASE_URL}microphones.json`).then((r) => r.json() as Promise<Catalogue>)
    .then((c) => { cat = c.mics.map(([m, model, type, tube, body, patterns]) => ({ maker: c.makers[m]!, model, type, tube: !!tube, body, patterns })); })
    .catch(() => { cat = []; });
  void loading.then(then);
}
const makers = () => [...new Set((cat ?? []).map((m) => m.maker))];
const modelsOf = (maker: string) => (cat ?? []).filter((m) => m.maker === maker);

/** A channel's mic, kept in this browser (both FADERS racks share it). */
const KEY = 'xtm.faders.mics';
export interface Chosen { maker: string; model: string; pattern?: string }
const CHOSEN: Record<string, Chosen> = (() => { try { return JSON.parse(localStorage.getItem(KEY) || '{}'); } catch { return {}; } })();
const save = () => { try { localStorage.setItem(KEY, JSON.stringify(CHOSEN)); } catch {} };
/** a channel's mic set from elsewhere (the placement's channel editor, src/modules/venue/editor.ts); null clears it */
export function setMic(n: number, c: Chosen | null): void {
  if (c && c.maker && c.model) CHOSEN[n] = c; else delete CHOSEN[n];
  save();
}
/** what is chosen for a channel (maker, model, pattern), whether the catalogue is in or not */
export const chosenOf = (n: number): Chosen | null => CHOSEN[n] ?? null;
/** the whole catalogue, once loaded (loadMics) */
export const micCatalogue = (): Mic[] => cat ?? [];
/** any channel with a mic chosen (the catalogue loaded at once then, for the scribble strips' sketches) */
export const anyMic = (): boolean => Object.keys(CHOSEN).length > 0;
export function micOf(n: number): (Mic & { pattern: string }) | null {
  const c = CHOSEN[n];
  const m = c && (cat ?? []).find((x) => x.maker === c.maker && x.model === c.model);
  if (!m) return null;
  return { ...m, pattern: c.pattern && m.patterns.includes(c.pattern) ? c.pattern : (m.patterns.includes('cardioid') ? 'cardioid' : m.patterns[0] ?? '') };
}

const TYPE = (m: Mic) => (m.tube ? 'TUBE' : m.type.toUpperCase());
const PAT_NAME: Record<string, string> = {
  omni: 'OMNI', 'wide-cardioid': 'WIDE CARDIOID', cardioid: 'CARDIOID', supercardioid: 'SUPER CARDIOID',
  hypercardioid: 'HYPER CARDIOID', 'figure-8': 'FIGURE 8', hemispherical: 'HEMI SPHERE', shotgun: 'SHOTGUN',
  multi: 'MULTI PATTERN', xy: 'X/Y STEREO', blumlein: 'BLUMLEIN', ms: 'M/S STEREO', binaural: 'BINAURAL',
};
export const patName = (p: string) => PAT_NAME[p] ?? p.toUpperCase();

/** The mic in silk screen, its pattern over it: the chosen pattern solid, the mic's others faint behind. */
function drawing(n: number, m: (Mic & { pattern: string }) | null): string {
  if (!m) return '<div class="mic-none">PICK A MAKER AND MODEL</div>';
  // a gooseneck is live: it sags, and the hand bends it (gooseneck.ts)
  if (m.body === 'gooseneck') return gooseneckSvg(n, svgOf(PATTERNS, m.pattern));
  const body = svgOf(BODIES, m.body);
  if (!body) return '';
  const pats = [m.pattern, ...m.patterns.filter((p) => p !== m.pattern)].map((p) => svgOf(PATTERNS, p)).filter(Boolean);
  return (renderPatterns as (b: string, p: string[], o?: object) => string)(body, pats as string[], { idPrefix: 'mic470' });
}

/** The chosen mic sketched on the channel's scribble strip in ballpoint (user, 2026-12-10: "if a transducer has been
 *  chosen it should draw it on the scribble"): its body and its pattern, small, at the tape's right; nothing if none */
export function micTape(n: number): string {
  const m = micOf(n);
  if (!m || m.body === 'gooseneck') return '';
  const body = svgOf(BODIES, m.body), pat = svgOf(PATTERNS, m.pattern);
  if (!body) return '';
  return `<span class="mf-tape-mic" aria-hidden="true" title="${`${m.maker} ${m.model} · ${patName(m.pattern)}`.replace(/"/g, '&quot;')}">${(renderPatterns as (b: string, p: string[], o?: object) => string)(body, pat ? [pat] : [], { idPrefix: `mtape${n}` })}</span>`;
}

/** A screen as big as the rings', with nothing to step: what the mic is (TYPE, or its one PATTERN). */
const shown = (title: string, id: string) =>
  `<div class="wbs-mod-grp dm-step mic-ro" data-title="${title}" data-step="${id}"><span class="dm-step-scr"></span></div>`;

/** The mic boards after the M470R: MIC (5) and SET (4), a whole rack with the module. */
export function micPanelHtml(n: number): string {
  const name = `${n > 8 ? 'ST' : 'CH'} ${n}`;
  const m = micOf(n);
  const board = (units: number, cls: string, label: string, body: string, foot: string) =>
    `<section class="ir-deep ir-pcb wbs-mod mic-board ${cls}" data-mic-board="${n}" data-rack-units="${units}" style="--rack-units:${units};--pcb:${pcbOf('M470R')}" aria-label="${label}">
      <div class="wbs-mod-top"><span>M470R</span><span>${label}</span></div>${body}<div class="ir-pcb-foot">${foot}</div></section>`;
  const pats = (m?.patterns.length ?? 0) > 1;
  return board(5, 'mic-art', `${name} MIC`, `<div class="mic-draw">${drawing(n, m)}</div>`, 'MICROPHONE')
    + board(4, 'mic-set', 'SET',
      `<div class="mic-rings">
        ${stepHtml('MAKER', 'maker', `${name} microphone maker`)}
        ${stepHtml('MODEL', 'model', `${name} microphone model`)}
        ${shown('TYPE', 'type')}
        ${pats ? stepHtml('PATTERN', 'pattern', `${name} polar pattern`) : shown('PATTERN', 'pattern')}
      </div>
      <button type="button" class="wbs-key mic-close" data-module-page="M470" title="The M470's back end, its repo and the consoles it came from">BACK END</button>
      <button type="button" class="wbs-key mic-close" data-deep-close title="Back to the rack (Escape, or hold the model number again)">CLOSE</button>`, 'MICROPHONE LIKE.AUDIO');
}

/** A name on the screens' two rows of eight: whole words where they fit, a longer word hyphenated
 *  (CONDENSER → CONDEN- / SER, SENNHEISER → SENNHEI- / SER), never broken mid-word without a hyphen. */
export function rows8(text: string): [string, string] {
  const out: string[] = [];
  let line = '';
  for (let w of text.toUpperCase().split(/\s+/).filter(Boolean)) {
    while (w) {
      const room = line ? 8 - line.length - 1 : 8;
      if (w.length <= room) { line = line ? `${line} ${w}` : w; w = ''; }
      else if (line) { out.push(line); line = ''; }
      else { out.push(`${w.slice(0, 7)}-`); w = w.slice(7); }
    }
  }
  if (line) out.push(line);
  return [out[0] ?? '', out[1] ?? ''];
}
const asOpts = (xs: string[], name = (x: string) => x): StepOpt[] => xs.map((x) => [x, name(x), undefined, rows8(name(x))] as const);
const ringsOf = (n: number, step: string): StepOpt[] => {
  const c = CHOSEN[n], m = micOf(n);
  if (step === 'maker') return asOpts(makers());
  if (step === 'model') return asOpts(modelsOf(c?.maker ?? makers()[0] ?? '').map((x) => x.model));
  return asOpts(m?.patterns ?? [], patName);
};

/** Show the screens: what the channel's mic is (call after drawing micPanelHtml). */
export function paintMicPanel(el: HTMLElement, n: number): void {
  const c = CHOSEN[n], m = micOf(n);
  paintNeck(el, n);
  for (const grp of el.querySelectorAll<HTMLElement>('.mic-set .dm-step')) {
    const step = grp.dataset.step!;
    if (grp.classList.contains('mic-ro')) {
      const v = !m ? '-' : step === 'type' ? TYPE(m) : patName(m.pattern);
      paintStep(grp, [[v, v, undefined, rows8(v)]], v, () => ({}), !!m);
      continue;
    }
    const cur = step === 'maker' ? c?.maker ?? '' : step === 'model' ? c?.model ?? '' : m?.pattern ?? '';
    const opts = ringsOf(n, step);
    // the catalogue not in yet (or a maker with no models): one blank state, the ring has nowhere to go
    paintStep(grp, opts.length ? opts : [['', '-']], cur,(v) => ({ 'mic-step': step, 'mic-val': v }), !!m);
  }
}

/** Each frame the rack shows: a gooseneck sags (`dt` seconds since the last). */
export function tickMic(el: HTMLElement, n: number, dt: number): void {
  if (sagNeck(n, Math.min(dt, 0.1))) paintNeck(el, n);
}
/** A press in the mic boards: a gooseneck taken in the hand. */
export function micPress(e: PointerEvent, el: HTMLElement, n: number): boolean {
  return grabNeck(e, () => paintNeck(el, n));
}

/** A click in the mic boards: a ring stepped or a screen's list. True if it was the mic's. */
export function micClick(e: Event, n: number, redraw: () => void): boolean {
  if ((e.target as HTMLElement).closest('.mic-ro')) return true; // what the mic is: nothing to choose
  if (stepScreenClick(e, (g) => ringsOf(n, g.dataset.step!), (g, v) => ({ 'mic-step': g.dataset.step!, 'mic-val': v }))) return true;
  const k = (e.target as HTMLElement).closest<HTMLElement>('[data-mic-step]');
  if (!k || !k.closest('.mic-set')) return false;
  const v = k.dataset.micVal!, step = k.dataset.micStep!;
  if (step === 'maker') CHOSEN[n] = { maker: v, model: modelsOf(v)[0]?.model ?? '' };
  else if (step === 'model') CHOSEN[n] = { maker: CHOSEN[n]?.maker ?? makers()[0] ?? '', model: v };
  else if (CHOSEN[n]) CHOSEN[n]!.pattern = v;
  save();
  redraw();
  return true;
}
