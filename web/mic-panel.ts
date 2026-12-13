/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The microphone of the M470R: its catalogue, the mic of each channel, and the MIC and SET boards.
 *
 * Why: the user asked for it (user, 2026-12-06: "on the M470R a microphone editor when the M470R is opened up",
 * "inside I want to see the mic type", "and I want to see the maker and model", "all of these microphones from
 * like.audio … to be referenced and available"). Hold the model number of the M470R: the module goes to rack position
 * 1, and the rest of the rack shows its inside, as for the deep settings of a module (src/modules/deep-panel.ts):
 *
 * - MIC (5): the mic drawn in silk screen, with its polar pattern on it. The drawings come from the
 *   Microphones.Like.audio submodule (drawings/render.js: body + pattern), through the XTM shell
 *   (src/modules/mic-drawings.ts).
 * - SET (4): MAKER and MODEL (BACK / NEXT rings; a click on the screen lists all), its TYPE, and its PATTERN (a ring
 *   of the patterns of the mic when it has more than one).
 *
 * The catalogue is public/microphones.json (tools/build-mics.mjs makes it from Research/microphones.json of the
 * submodule). The face gets it the first time a mic panel opens. This browser keeps the mic of each channel, as its
 * name. Used by: index.ts, tape-stack.ts, src/modules/venue/editor.ts.
 */

import { stepHtml, paintStep, stepScreenClick, type StepOpt } from '../../src/views/xtm/lib/dot-step';
import { pcbOf } from '../../src/modules/deep-panel';
import { gooseneckSvg, paintNeck, sagNeck, grabNeck } from './gooseneck';
import { renderPatterns, BODIES, PATTERNS } from '../../src/modules/mic-drawings';

/** Gives the SVG of `name` from a set of drawings. Why: the bodies and the patterns are found by their file names. */
const svgOf = (set: Record<string, string>, name: string) => Object.entries(set).find(([p]) => p.endsWith(`/${name}.svg`))?.[1];

/** One microphone: maker, model, type (DYNAMIC, CONDENSER …), tube, its drawing and its patterns. */
export interface Mic { maker: string; model: string; type: string; tube: boolean; body: string; patterns: string[] }
/** The catalogue file: the makers, then each mic as a row. */
interface Catalogue { makers: string[]; mics: [maker: number, model: string, type: string, tube: 0 | 1, body: string, patterns: string[]][] }

/** The catalogue when it is in (null before). */
let cat: Mic[] | null = null;
/** The fetch of the catalogue (null before the first call). */
let loading: Promise<void> | null = null;
/** Gets the catalogue once, and calls `then` when it is in. Why: the panels and the tapes need it, but only when shown. */
export function loadMics(then: () => void): void {
  if (cat) return;
  loading ??= fetch(`${import.meta.env.BASE_URL}microphones.json`).then((r) => r.json() as Promise<Catalogue>)
    .then((c) => { cat = c.mics.map(([m, model, type, tube, body, patterns]) => ({ maker: c.makers[m]!, model, type, tube: !!tube, body, patterns })); })
    .catch(() => { cat = []; });
  void loading.then(then);
}
/** Gives each maker in the catalogue. */
const makers = () => [...new Set((cat ?? []).map((m) => m.maker))];
/** Gives each mic of `maker`. */
const modelsOf = (maker: string) => (cat ?? []).filter((m) => m.maker === maker);

/** The storage key of the mic of each channel, kept in this browser (both FADERS racks share it). */
const KEY = 'xtm.faders.mics';
/** The mic of a channel: maker, model and pattern. */
export interface Chosen { maker: string; model: string; pattern?: string }
/** The mic of each channel, by channel number. */
const CHOSEN: Record<string, Chosen> = (() => { try { return JSON.parse(localStorage.getItem(KEY) || '{}'); } catch { return {}; } })();
/** Writes the mics to localStorage. */
const save = () => { try { localStorage.setItem(KEY, JSON.stringify(CHOSEN)); } catch {} };
/** Sets the mic of channel n from another place (the channel editor of the placement, src/modules/venue/editor.ts). Null clears it. */
export function setMic(n: number, c: Chosen | null): void {
  if (c && c.maker && c.model) CHOSEN[n] = c; else delete CHOSEN[n];
  save();
}
/** Gives the mic of channel n (maker, model, pattern), also before the catalogue is in. */
export const chosenOf = (n: number): Chosen | null => CHOSEN[n] ?? null;
/** Gives the whole catalogue after loadMics ([] before). */
export const micCatalogue = (): Mic[] => cat ?? [];
/** Tells if a channel has a mic. Then the catalogue loads at once, for the sketches on the scribble strips. */
export const anyMic = (): boolean => Object.keys(CHOSEN).length > 0;
/** Gives the mic of channel n from the catalogue, with its pattern (cardioid or the first one by default), or null. */
export function micOf(n: number): (Mic & { pattern: string }) | null {
  const c = CHOSEN[n];
  const m = c && (cat ?? []).find((x) => x.maker === c.maker && x.model === c.model);
  if (!m) return null;
  return { ...m, pattern: c.pattern && m.patterns.includes(c.pattern) ? c.pattern : (m.patterns.includes('cardioid') ? 'cardioid' : m.patterns[0] ?? '') };
}

/** Gives the TYPE text of a mic (TUBE for a tube mic). */
const TYPE = (m: Mic) => (m.tube ? 'TUBE' : m.type.toUpperCase());
/** The names of the polar patterns on the screens. */
const PAT_NAME: Record<string, string> = {
  omni: 'OMNI', 'wide-cardioid': 'WIDE CARDIOID', cardioid: 'CARDIOID', supercardioid: 'SUPER CARDIOID',
  hypercardioid: 'HYPER CARDIOID', 'figure-8': 'FIGURE 8', hemispherical: 'HEMI SPHERE', shotgun: 'SHOTGUN',
  multi: 'MULTI PATTERN', xy: 'X/Y STEREO', blumlein: 'BLUMLEIN', ms: 'M/S STEREO', binaural: 'BINAURAL',
};
/** Gives the screen name of a polar pattern. */
export const patName = (p: string) => PAT_NAME[p] ?? p.toUpperCase();

/** Gives the drawing of the mic in silk screen, with its pattern on it: the chosen pattern solid, the other patterns faint behind. */
function drawing(n: number, m: (Mic & { pattern: string }) | null): string {
  if (!m) return '<div class="mic-none">PICK A MAKER AND MODEL</div>';
  // A gooseneck is live: it sags, and the hand bends it (gooseneck.ts).
  if (m.body === 'gooseneck') return gooseneckSvg(n, svgOf(PATTERNS, m.pattern));
  const body = svgOf(BODIES, m.body);
  if (!body) return '';
  const pats = [m.pattern, ...m.patterns.filter((p) => p !== m.pattern)].map((p) => svgOf(PATTERNS, p)).filter(Boolean);
  return (renderPatterns as (b: string, p: string[], o?: object) => string)(body, pats as string[], { idPrefix: 'mic470' });
}

/** Gives a sketch of the mic of the channel in ballpoint on its scribble strip (user, 2026-12-10: "if a transducer has
 *  been chosen it should draw it on the scribble"): its body and its pattern, small, at the right of the tape. Nothing
 *  if there is no mic. */
export function micTape(n: number): string {
  const m = micOf(n);
  if (!m || m.body === 'gooseneck') return '';
  const body = svgOf(BODIES, m.body), pat = svgOf(PATTERNS, m.pattern);
  if (!body) return '';
  return `<span class="mf-tape-mic" aria-hidden="true" title="${`${m.maker} ${m.model} · ${patName(m.pattern)}`.replace(/"/g, '&quot;')}">${(renderPatterns as (b: string, p: string[], o?: object) => string)(body, pat ? [pat] : [], { idPrefix: `mtape${n}` })}</span>`;
}

/** Gives a screen as large as a ring screen, without steps: what the mic is (TYPE, or its one PATTERN). */
const shown = (title: string, id: string) =>
  `<div class="wbs-mod-grp dm-step mic-ro" data-title="${title}" data-step="${id}"><span class="dm-step-scr"></span></div>`;

/** Gives the mic boards after the M470R: MIC (5) and SET (4), a full rack with the module. Why: index.ts shows them when the mic opens. */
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

/** Gives a name on the two rows of eight of a screen: whole words where they fit, a longer word with a hyphen
 *  (CONDENSER → CONDEN- / SER, SENNHEISER → SENNHEI- / SER). A word never breaks without a hyphen. */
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
/** Gives the ring options of a list of names. */
const asOpts = (xs: string[], name = (x: string) => x): StepOpt[] => xs.map((x) => [x, name(x), undefined, rows8(name(x))] as const);
/** Gives the options of ring `step` (maker, model, pattern) for channel n. */
const ringsOf = (n: number, step: string): StepOpt[] => {
  const c = CHOSEN[n], m = micOf(n);
  if (step === 'maker') return asOpts(makers());
  if (step === 'model') return asOpts(modelsOf(c?.maker ?? makers()[0] ?? '').map((x) => x.model));
  return asOpts(m?.patterns ?? [], patName);
};

/** Paints the screens with the mic of the channel. Call it after micPanelHtml. */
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
    // The catalogue is not in yet (or a maker has no models): one blank state. The ring cannot step.
    paintStep(grp, opts.length ? opts : [['', '-']], cur,(v) => ({ 'mic-step': step, 'mic-val': v }), !!m);
  }
}

/** Lets a gooseneck sag in each frame while the rack shows (`dt`: seconds since the last frame). */
export function tickMic(el: HTMLElement, n: number, dt: number): void {
  if (sagNeck(n, Math.min(dt, 0.1))) paintNeck(el, n);
}
/** Handles a press on the mic boards: the hand takes a gooseneck. True if it did. */
export function micPress(e: PointerEvent, el: HTMLElement, n: number): boolean {
  return grabNeck(e, () => paintNeck(el, n));
}

/** Handles a click on the mic boards: a ring step or the list of a screen. True if the click was for the mic. */
export function micClick(e: Event, n: number, redraw: () => void): boolean {
  if ((e.target as HTMLElement).closest('.mic-ro')) return true; // What the mic is: nothing to choose.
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
