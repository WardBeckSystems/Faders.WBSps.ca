/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (1@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * A live gooseneck on the M470R's MIC board (user, 2026-12-06: "I would like a goose neck", "and it should be
 * falling slowly", "then the user can move the gooseneck").
 *
 * The neck is a chain of short segments standing on a desk flange. Gravity bends it slowly: every joint creeps by
 * the weight hanging past it (the segments beyond and the capsule at the tip), as a tired gooseneck sags, until it
 * rests on the desk. Drag the capsule (or anywhere on the board) and the neck follows (FABRIK: the base stays put,
 * each joint bends at most MAX_BEND); let go and it starts to sag again. The polar pattern rides on the capsule,
 * on axis the way the capsule points.
 *
 * The shape is kept per channel here, so the board drawn again (the rack redraws on every TAP change) keeps it.
 * Stepped only while the rack shows (FadersView.paint, on shownFrames).
 */

const N = 16;             // segments
const L = 8.5;            // each segment's length, viewBox units (the board is 0 0 200 200)
const FLOOR = 184;        // the desk
const BASE = { x: 70, y: FLOOR - 15 }; // the neck leaves the flange's stub
const CREEP = 1.2e-6;     // how fast it sags: radians per second per unit of torque (every joint creeps, so the
                          // tip turns by their sum: about half a minute from standing to resting on the desk)
const MAX_RATE = 0.004;   // …and never faster than this at one joint (radians per second)
const TIP_MASS = 7;       // the capsule, in segments' weight
const MAX_BEND = (32 * Math.PI) / 180; // the tightest a coil bends at one joint
const CAPSULE = 22;       // the capsule's length
const REACH = 46;         // the pattern's 0 dB radius on the board

interface Neck { a: number[]; drag: boolean }
const NECKS = new Map<number, Neck>();
/** A fresh neck: up from the flange, curving over to the right. */
const fresh = (): Neck => ({ a: Array.from({ length: N }, (_, i) => -Math.PI / 2 + (i / (N - 1)) * (Math.PI / 2) * 0.95), drag: false });
const neckOf = (n: number) => { let k = NECKS.get(n); if (!k) NECKS.set(n, (k = fresh())); return k; };

/** The joints' positions from the angles. */
function joints(a: number[]): { x: number; y: number }[] {
  const p = [{ ...BASE }];
  for (let i = 0; i < N; i++) p.push({ x: p[i]!.x + L * Math.cos(a[i]!), y: p[i]!.y + L * Math.sin(a[i]!) });
  return p;
}

/** The pattern's drawing without its own <svg> (and title): its lobes and rings, to sit on the capsule. */
const inner = (svg: string) => svg.replace(/^[\s\S]*?<svg[^>]*>/, '').replace(/<\/svg>\s*$/, '').replace(/<title>[\s\S]*?<\/title>/, '');

/** The board's drawing: flange, neck, capsule, pattern. Its moving parts are set by paintNeck. */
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

/** Draw the neck as it is now into its board (if it shows). */
export function paintNeck(root: ParentNode, n: number): void {
  const svg = root.querySelector<SVGSVGElement>(`[data-gooseneck="${n}"]`);
  if (!svg) return;
  const k = neckOf(n), p = joints(k.a);
  // a smooth line through the joints: quadratic curves between their midpoints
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
  // the pattern's centre on the diaphragm, its on-axis (up in its drawing) along the capsule
  const c = { x: tip.x + Math.cos(k.a[N - 1]!) * (CAPSULE - 6), y: tip.y + Math.sin(k.a[N - 1]!) * (CAPSULE - 6) };
  svg.querySelector('.gn-pattern')?.setAttribute('transform', `translate(${c.x.toFixed(1)} ${c.y.toFixed(1)}) rotate(${(deg + 90).toFixed(1)})`);
  svg.querySelector('.gn-grab')?.setAttribute('cx', c.x.toFixed(1));
  svg.querySelector('.gn-grab')?.setAttribute('cy', c.y.toFixed(1));
}

/** Where the capsule is (for tests). */
export const tipOf = (n: number) => joints(neckOf(n).a)[N]!;

/** Gravity, `dt` seconds of it: each joint creeps by the weight past it. True if it moved. */
export function sagNeck(n: number, dt: number): boolean {
  const k = neckOf(n);
  if (k.drag) return false;
  let moved = false;
  for (let i = 0; i < N; i++) {
    const p = joints(k.a);
    // the moment about joint i: each segment past it at its centre, the capsule at the tip (y down: a mass to the
    // right turns the rest clockwise, i.e. the angles grow)
    let torque = TIP_MASS * (p[N]!.x - p[i]!.x);
    for (let j = i; j < N; j++) torque += (p[j]!.x + p[j + 1]!.x) / 2 - p[i]!.x;
    const step = Math.max(-MAX_RATE, Math.min(MAX_RATE, CREEP * torque)) * dt;
    if (Math.abs(step) < 1e-7) continue;
    const next = k.a.map((v, j) => (j >= i ? v + step : v));
    // it rests on the desk: no part below it, and no tighter bend than a coil allows
    if (joints(next).some((q) => q.y > FLOOR + 0.01) || (i > 0 && Math.abs(next[i]! - next[i - 1]!) > MAX_BEND)) continue;
    k.a = next;
    moved = true;
  }
  return moved;
}

/** Bend the neck so its capsule reaches `t` (FABRIK, the base fixed, each joint at most MAX_BEND, above the desk). */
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
  // back to angles, each bend limited
  const a: number[] = [];
  for (let i = 0; i < N; i++) {
    let v = Math.atan2(p[i + 1]!.y - p[i]!.y, p[i + 1]!.x - p[i]!.x);
    if (i > 0) {
      let rel = v - a[i - 1]!;
      rel = Math.atan2(Math.sin(rel), Math.cos(rel));
      v = a[i - 1]! + Math.max(-MAX_BEND, Math.min(MAX_BEND, rel));
    } else v = Math.max(-Math.PI + 0.15, Math.min(-0.15, v)); // the first segment leaves the flange upward
    a.push(v);
  }
  if (!joints(a).some((q) => q.y > FLOOR + 0.01)) k.a = a;
}

/** Drag on a gooseneck board: true if the press was on one (the neck follows the pointer until let go). */
export function grabNeck(e: PointerEvent, onMove: () => void): boolean {
  const svg = (e.target as Element).closest<SVGSVGElement>('svg[data-gooseneck]');
  if (!svg || e.button !== 0) return false;
  const n = +svg.dataset.gooseneck!, k = neckOf(n);
  e.preventDefault();
  k.drag = true;
  const at = (ev: PointerEvent) => {
    // the board may have been drawn again since the press: find it anew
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
