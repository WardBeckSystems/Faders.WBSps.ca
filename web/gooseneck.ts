/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * A live gooseneck on the MIC board of the M470R.
 *
 * Why: the user asked for it (user, 2026-12-06: "I would like a goose neck", "and it should be falling slowly", "then
 * the user can move the gooseneck"). Used by: mic-panel.ts, src/styleguide/controls.ts.
 *
 * - The neck is a chain of short segments on a desk flange.
 * - Gravity bends it slowly: each joint moves by the weight past it (the segments after it and the capsule at the tip),
 *   as an old gooseneck sags, until it rests on the desk.
 * - Drag the capsule (or any point on the board): the neck follows (FABRIK: the base stays, each joint bends max.
 *   MAX_BEND). On release, it starts to sag again.
 * - The polar pattern moves with the capsule, on the axis of the capsule.
 *
 * This file keeps the shape of each channel, so that a new draw of the board (the rack draws again at each TAP change)
 * keeps it. It moves only while the rack shows (FadersView.paint, on shownFrames).
 */

const N = 16;             // The number of segments.
const L = 8.5;            // The length of each segment, viewBox units (the board is 0 0 200 200).
const FLOOR = 184;        // The desk.
const BASE = { x: 70, y: FLOOR - 15 }; // The neck starts at the stub of the flange.
const CREEP = 1.2e-6;     // The speed of the sag: radians per second per unit of torque. Each joint moves, so the tip
                          // turns by their sum: approx. 30 s from upright to the desk.
const MAX_RATE = 0.004;   // The maximum speed at one joint (radians per second).
const TIP_MASS = 7;       // The weight of the capsule, in segments.
const MAX_BEND = (32 * Math.PI) / 180; // The maximum bend of a coil at one joint.
const CAPSULE = 22;       // The length of the capsule.
const REACH = 46;         // The 0 dB radius of the pattern on the board.

/** One neck: the angle of each segment, and true while the hand drags it. */
interface Neck { a: number[]; drag: boolean }
/** The neck of each channel. */
const NECKS = new Map<number, Neck>();
/** Gives a new neck: up from the flange, with a curve to the right. */
const fresh = (): Neck => ({ a: Array.from({ length: N }, (_, i) => -Math.PI / 2 + (i / (N - 1)) * (Math.PI / 2) * 0.95), drag: false });
/** Gives the neck of channel n (a new neck the first time). */
const neckOf = (n: number) => { let k = NECKS.get(n); if (!k) NECKS.set(n, (k = fresh())); return k; };

/** Gives the positions of the joints from the angles. */
function joints(a: number[]): { x: number; y: number }[] {
  const p = [{ ...BASE }];
  for (let i = 0; i < N; i++) p.push({ x: p[i]!.x + L * Math.cos(a[i]!), y: p[i]!.y + L * Math.sin(a[i]!) });
  return p;
}

/** Gives the drawing of the pattern without its own <svg> (and title): its lobes and rings, to put on the capsule. */
const inner = (svg: string) => svg.replace(/^[\s\S]*?<svg[^>]*>/, '').replace(/<\/svg>\s*$/, '').replace(/<title>[\s\S]*?<\/title>/, '');

/** Gives the drawing of the board: flange, neck, capsule, pattern. paintNeck sets its moving parts. */
export function gooseneckSvg(n: number, patternSvg: string | undefined): string {
  const mesh = `gn-mesh-${n}`;
  return `<svg class="mic-gooseneck" data-gooseneck="${n}" viewBox="0 0 200 200" preserveAspectRatio="xMidYMid meet" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" stroke-linecap="round">
    <defs><pattern id="${mesh}" width="3" height="3" patternUnits="userSpaceOnUse"><path d="M0 0L3 3M3 0L0 3" stroke-width="0.5"/></pattern></defs>
    <path d="M8 ${FLOOR + 0.5}H192" stroke-opacity="0.45"/>
    <path d="M${BASE.x - 26} ${FLOOR}q2-9 14-10h24q12 1 14 10z"/>
    <path d="M${BASE.x - 6} ${FLOOR - 10}v-5h12v5"/>
    <g class="gn-pattern">${patternSvg ? `<g transform="scale(${REACH / 80})">${inner(patternSvg)}</g>` : ''}</g>
    <path class="gn-neck" stroke-width="6"/>
    <path class="gn-coil" stroke-width="9" stroke-dasharray="0.8 2.2" stroke-linecap="butt"/>
    <g class="gn-capsule"><rect x="0" y="-5" width="${CAPSULE}" height="10" rx="3"/><rect x="${CAPSULE - 11}" y="-5" width="11" height="10" rx="3" fill="url(#${mesh})"/><path d="M${CAPSULE - 13} -5v10"/></g>
    <circle class="gn-grab" r="16" fill="transparent" stroke="none" style="cursor:grab"/>
  </svg>`;
}

/** Draws the neck as it is now into its board (if the board shows). */
export function paintNeck(root: ParentNode, n: number): void {
  const svg = root.querySelector<SVGSVGElement>(`[data-gooseneck="${n}"]`);
  if (!svg) return;
  const k = neckOf(n), p = joints(k.a);
  // A smooth line through the joints: quadratic curves between their midpoints.
  let d = `M${p[0]!.x.toFixed(1)} ${p[0]!.y.toFixed(1)}`;
  for (let i = 1; i < p.length - 1; i++) {
    const m = { x: (p[i]!.x + p[i + 1]!.x) / 2, y: (p[i]!.y + p[i + 1]!.y) / 2 };
    d += `Q${p[i]!.x.toFixed(1)} ${p[i]!.y.toFixed(1)} ${m.x.toFixed(1)} ${m.y.toFixed(1)}`;
  }
  const tip = p[N]!;
  d += `L${tip.x.toFixed(1)} ${tip.y.toFixed(1)}`;
  svg.querySelector('.gn-neck')?.setAttribute('d', d);
  svg.querySelector('.gn-coil')?.setAttribute('d', d);
  const deg = (k.a[N - 1]! * 180) / Math.PI;
  svg.querySelector('.gn-capsule')?.setAttribute('transform', `translate(${tip.x.toFixed(1)} ${tip.y.toFixed(1)}) rotate(${deg.toFixed(1)})`);
  // The centre of the pattern on the diaphragm. Its axis (up in its drawing) is along the capsule.
  const c = { x: tip.x + Math.cos(k.a[N - 1]!) * (CAPSULE - 6), y: tip.y + Math.sin(k.a[N - 1]!) * (CAPSULE - 6) };
  svg.querySelector('.gn-pattern')?.setAttribute('transform', `translate(${c.x.toFixed(1)} ${c.y.toFixed(1)}) rotate(${(deg + 90).toFixed(1)})`);
  svg.querySelector('.gn-grab')?.setAttribute('cx', c.x.toFixed(1));
  svg.querySelector('.gn-grab')?.setAttribute('cy', c.y.toFixed(1));
}

/** Gives the position of the capsule. Why: the tests use it. */
export const tipOf = (n: number) => joints(neckOf(n).a)[N]!;

/** Applies `dt` seconds of gravity: each joint moves by the weight past it. Returns true if the neck moved. */
export function sagNeck(n: number, dt: number): boolean {
  const k = neckOf(n);
  if (k.drag) return false;
  let moved = false;
  for (let i = 0; i < N; i++) {
    const p = joints(k.a);
    // The moment about joint i: each segment past it at its centre, and the capsule at the tip (y is down: a mass to
    // the right turns the rest clockwise, thus the angles increase).
    let torque = TIP_MASS * (p[N]!.x - p[i]!.x);
    for (let j = i; j < N; j++) torque += (p[j]!.x + p[j + 1]!.x) / 2 - p[i]!.x;
    const step = Math.max(-MAX_RATE, Math.min(MAX_RATE, CREEP * torque)) * dt;
    if (Math.abs(step) < 1e-7) continue;
    const next = k.a.map((v, j) => (j >= i ? v + step : v));
    // It rests on the desk: no part goes below it, and no bend is tighter than a coil allows.
    if (joints(next).some((q) => q.y > FLOOR + 0.01) || (i > 0 && Math.abs(next[i]! - next[i - 1]!) > MAX_BEND)) continue;
    k.a = next;
    moved = true;
  }
  return moved;
}

/** Bends the neck so that its capsule reaches `t` (FABRIK: the base stays, each joint max. MAX_BEND, above the desk). */
function reach(k: Neck, t: { x: number; y: number }): void {
  let p = joints(k.a);
  const span = N * L, dx = t.x - BASE.x, dy = t.y - BASE.y, dist = Math.hypot(dx, dy);
  if (dist > span) t = { x: BASE.x + (dx / dist) * span, y: BASE.y + (dy / dist) * span };
  t = { x: t.x, y: Math.min(t.y, FLOOR - 4) };
  const toward = (from: { x: number; y: number }, to: { x: number; y: number }) => {
    const h = Math.hypot(to.x - from.x, to.y - from.y) || 1;
    return { x: from.x + ((to.x - from.x) / h) * L, y: from.y + ((to.y - from.y) / h) * L };
  };
  for (let it = 0; it < 12; it++) {
    p[N] = { ...t };
    for (let i = N - 1; i >= 0; i--) p[i] = toward(p[i + 1]!, p[i]!);
    p[0] = { ...BASE };
    for (let i = 0; i < N; i++) p[i + 1] = toward(p[i]!, p[i + 1]!);
  }
  // Back to angles, with a limit on each bend.
  const a: number[] = [];
  for (let i = 0; i < N; i++) {
    let v = Math.atan2(p[i + 1]!.y - p[i]!.y, p[i + 1]!.x - p[i]!.x);
    if (i > 0) {
      let rel = v - a[i - 1]!;
      rel = Math.atan2(Math.sin(rel), Math.cos(rel));
      v = a[i - 1]! + Math.max(-MAX_BEND, Math.min(MAX_BEND, rel));
    } else v = Math.max(-Math.PI + 0.15, Math.min(-0.15, v)); // The first segment goes up from the flange.
    a.push(v);
  }
  if (!joints(a).some((q) => q.y > FLOOR + 0.01)) k.a = a;
}

/** Starts a drag on a gooseneck board. Returns true if the press was on one. The neck follows the pointer until release. */
export function grabNeck(e: PointerEvent, onMove: () => void): boolean {
  const svg = (e.target as Element).closest<SVGSVGElement>('svg[data-gooseneck]');
  if (!svg || e.button !== 0) return false;
  const n = +svg.dataset.gooseneck!, k = neckOf(n);
  e.preventDefault();
  k.drag = true;
  const at = (ev: PointerEvent) => {
    // The board can be drawn again after the press: find it again.
    const s = document.querySelector<SVGSVGElement>(`svg[data-gooseneck="${n}"]`) ?? svg;
    const m = s.getScreenCTM();
    if (!m) return;
    const q = new DOMPoint(ev.clientX, ev.clientY).matrixTransform(m.inverse());
    reach(k, { x: q.x, y: q.y });
    onMove();
  };
  at(e);
  const move = (ev: PointerEvent) => at(ev);
  const up = () => { k.drag = false; window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', up); window.removeEventListener('pointercancel', up); };
  window.addEventListener('pointermove', move);
  window.addEventListener('pointerup', up);
  window.addEventListener('pointercancel', up);
  return true;
}
