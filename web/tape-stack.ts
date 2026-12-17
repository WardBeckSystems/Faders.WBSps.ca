/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The name tapes of the channels, and the stack of old tapes below the top tape.
 *
 * Why a separate file: the tapes are kept in this browser, apart from the state of the TAP, and a new source changes
 * them. M470F.ts re-exports the public items. Used by: M470F.ts, index.ts, console-inserts.ts, src/modules/venue/set.ts.
 */

import { maskingTape, tapeStore } from '../../src/modules/masking-tape';
import { micTape } from './mic-panel';
import { esc } from './strip-keys';
import { sourceName } from './lost-source';
import { racks } from '../../src/audio/engine/racks';
import { type FaderCh } from './faders';

/** The names of the channels on their tapes, kept in this browser (both FADERS racks share them). The names from
 *  before the tapes (xtm.faders.names) carry over. */
export const names = (() => {
  const t = tapeStore('xtm.faders');
  if (!Object.keys(t.text).length) {
    try { Object.assign(t.text, JSON.parse(localStorage.getItem('xtm.faders.names') || '{}')); } catch { /* none */ }
  }
  return t;
})();

/**
 * One tape in the stack of a channel (user, 2026-12-10: "i changed the router name so the masking tape should go to a
 * new tape", "another piece of masking tape goes OVER the old one", "with a little bit of the old one there so the user
 * can go backward to the last source", "then on the right side is the new source", "so a user can stack inputs").
 *
 * A new source puts a new tape on top of the old one. Each old tape shows a strip on the left. A click on a strip goes
 * back to its source. UNSTACK in the label maker removes them. The newest is last. This browser keeps them
 * (xtm.faders.tapestack).
 */
export interface StackedTape { flow: string; label: string; text?: string; col?: string; ink?: string }
/** The storage keys: the stacks, and the last source seen on each channel. */
const STACK_KEY = 'xtm.faders.tapestack', FLOW_KEY = 'xtm.faders.tapeflow';
/** The maximum number of tapes kept below the top tape. */
export const STACK_MAX = 4;
/** Reads a JSON record from localStorage ({} on an error). */
const readJson = <T,>(k: string): Record<string, T> => { try { return JSON.parse(localStorage.getItem(k) || '{}') ?? {}; } catch { return {}; } };
/** Writes a JSON record to localStorage (nothing in a private window). */
const writeJson = (k: string, v: unknown) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* private window */ } };
/** Gives the stack of old tapes of channel n. */
export const tapeStack = (n: number): StackedTape[] => readJson<StackedTape[]>(STACK_KEY)[String(n)] ?? [];
/** Sets the stack of old tapes of channel n (max. STACK_MAX; empty removes it). */
export function setTapeStack(n: number, s: StackedTape[]): void {
  const all = readJson<StackedTape[]>(STACK_KEY);
  if (s.length) all[String(n)] = s.slice(-STACK_MAX); else delete all[String(n)];
  writeJson(STACK_KEY, all);
}
/** Tells if a tape holds the start of its flow's id (98662B79-7725-43): the tapes of before XTM#161 wrote it. */
const idTape = (text: string | undefined, flow: string): boolean => !!text && /^[0-9a-f]{8}-/i.test(flow) && text === flow.toUpperCase().slice(0, 16);
/**
 * Records the source of channel `c` now. A new source puts a new tape on top of the old one (with the name of the
 * source). A source that is already in the stack comes back to the top. Returns true when the tapes changed.
 *
 * Why: index.ts calls it before each render, so that the tapes follow the sources.
 */
export function stackSource(c: FaderCh): boolean {
  const k = String(c.ch), flows = readJson<{ flow: string; label: string }>(FLOW_KEY), was = flows[k];
  const name = sourceName(c.flow, c.label);
  if (was && was.flow === c.flow) {
    if (!idTape(names.text[k], c.flow)) return false;
    if (name) names.text[k] = name.toUpperCase().slice(0, 16); else delete names.text[k];
    names.save();
    return true;
  }
  if (c.flow && !name && !racks.flows.length) return false; // The list gives the name: wait for it.
  flows[k] = { flow: c.flow, label: c.label };
  writeJson(FLOW_KEY, flows);
  if (!was) return false; // The first source seen: no tape to put a new tape on.
  const stack = tapeStack(c.ch);
  stack.push({ flow: was.flow, label: was.label, text: names.text[k], col: names.col[k], ink: names.ink[k] });
  const back = stack.findIndex((t) => t.flow === c.flow && t !== stack[stack.length - 1]);
  if (back >= 0) {
    const [t] = stack.splice(back, 1);
    if (t.text) names.text[k] = t.text; else delete names.text[k];
    if (t.col) names.col[k] = t.col; else delete names.col[k];
    if (t.ink) names.ink[k] = t.ink; else delete names.ink[k];
  } else {
    // The new tape shows the name of the new source (the item upstream that feeds it), never its id. With no name
    // known, it shows the name of the channel.
    const say = name.toUpperCase().slice(0, 16);
    if (say) names.text[k] = say; else delete names.text[k];
    delete names.col[k];
    delete names.ink[k];
  }
  names.save();
  setTapeStack(c.ch, stack);
  return true;
}
/** Gives the strips of the old tapes on the left (the oldest at the far left), then the top tape and the mic sketch. */
export function stackedTapes(n: number, name: string): string {
  const under = tapeStack(n).slice(-STACK_MAX), k = under.length;
  const strips = under.map((t, i) => {
    const one = { text: { u: idTape(t.text, t.flow) ? t.label : t.text || t.label || '' }, col: { u: t.col ?? '' }, ink: { u: t.ink ?? '' }, save() {} };
    return `<button type="button" class="mf-back" data-mf-back="${n}" data-mf-back-flow="${esc(t.flow)}" style="left:${i * 12}px" title="${esc(`BACK: ${t.label || t.flow || 'nothing'}`)}">${
      maskingTape(one, 'u', '', { cls: 'mf-name mf-under', seed: `${n}.${t.flow}` }).replace(/ data-mtape="[^"]*"| role="button"| tabindex="0"| title="[^"]*"/g, '')}</button>`;
  }).join('');
  return `<div class="mf-tapes" style="--under:${k}">${strips}${maskingTape(names, String(n), name, { cls: 'mf-name', attrs: ` data-mf-name="${n}"` })}${micTape(n)}</div>`;
}
