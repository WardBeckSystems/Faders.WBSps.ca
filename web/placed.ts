/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The values that a placed channel takes from the placement: its name, its level, PAN, PUSH and PICK.
 *
 * Why a separate file: channel n is position n of the placement (user, 2026-12-09: "these channels should reflect the
 * placement names", "and the levels"). This job is apart from the drawing of the module. M470F.ts re-exports it.
 * Used by: M470F.ts, index.ts and console-inserts.ts (through M470F.ts).
 */

import { placement, placementLive } from '../../src/modules/venue/current';
import { PLACED, FADER_OFF, FADER_MAX, type FaderCh } from './faders';

/** Gives the live placement if channel n is one of its channels (25 … 48 are the user's own, never placed: user,
 *  2026-12-12). Why: a placed channel follows its position on the map. */
export const placedLive = (n: number) => (n <= PLACED ? placementLive() : null);
/** Gives the placement if channel n is one of its channels. Why: a change on the fader moves the position too. */
export const placed = (n: number) => (n <= PLACED ? placement() : null);
/** Gives the level of the channel as the fader shows it: the level of position n of the placement (−60 off … +10, the
 *  top of the fader is +15), else the level of the channel (user, 2026-12-09: "these channels should reflect the
 *  placement names", "and the levels"). */
export function levelOf(c: FaderCh): number {
  const p = placedLive(c.ch);
  if (!p) return c.level_db;
  const v = p.level(c.ch);
  return v <= -60 ? FADER_OFF : Math.min(FADER_MAX, v);
}
/** Gives PAN from position n of the placement (its x), else the PAN of the channel. Why: PAN follows the map. */
export function panOf(c: FaderCh): number {
  const p = placedLive(c.ch);
  return p ? Math.max(-1, Math.min(1, p.xy(c.ch)[0])) : c.pan;
}
/** Gives PICK from position n of the placement (its height, the 3D STAGE), else the PICK of the channel. */
export function pullOf(c: FaderCh): number {
  const p = placedLive(c.ch);
  // Past half way, the knob brings it down (user, 2026-12-09: "when past 50 % pull it should then start coming
  // downwards instead of upwards"). The knob is the height turned over: left of centre up, right of centre down.
  return p?.z ? -p.z(c.ch) : c.pull ?? 0;
}

/** Gives PUSH from position n of the placement (its depth, closer … away as −1 … +1), else the PUSH of the channel. */
export function pushOf(c: FaderCh): number {
  const p = placedLive(c.ch);
  if (!p) return c.push ?? 0;
  const [far, near] = p.depth, y = p.xy(c.ch)[1];
  return Math.max(-1, Math.min(1, 1 - (2 * (y - far)) / (near - far)));
}
/** Gives the depth on the placement for a PUSH (−1 closer … +1 away; user, 2026-12-09: "push away", "closer and
 *  away"). Why: PUSH moves the position on the map. */
export const depthOf = (push: number): number | null => {
  const p = placement();
  return p ? p.depth[0] + ((1 - push) / 2) * (p.depth[1] - p.depth[0]) : null;
};
/** Gives the name of channel n: the name of position n of the placement, else CH n. */
export const chName = (n: number): string => placed(n)?.name(n) || `CH ${n}`;
