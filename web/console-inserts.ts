/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The console's own inserts, the TAP's racks (Faders.WBSps.ca/rust insert_module / the sub-groups' inserts):
 *
 *   CONSOLE EQ   (user, 2026-12-10: "a rack of M462B for channels 1-8, M462A for 9-16, then … M462 for 17-24", "the
 *                EQs are inserted between the router and the fader"): six racks of eight, CH n's EQ insert.
 *                Bank b's module k is <model>.<11 + k>: M462B.11 … M462B.18, M462A.11 … .18, M462.11 … .18, then for
 *                CH 25-48 (2026-12-12, not placed) the same three at .51 … .58.
 *   SUMMING FX   (user, 2026-12-10: "in the summing section, I would like a compressor and EQ for each summing", "M466M
 *                with those compressors"): sub-group n's EQ M462B.<30 + n>, its compressor M466.<30 + n> and that
 *                compressor's M466M meter. Rack 1 the eight EQs, racks 2 and 3 four M466 + M466M pairs each.
 */

import { InsertRack, type InsertFace } from '../../src/modules/insert-rack';
import { M462B } from '../../Filters.WBSps.ca/web/M462B';
import { M462A } from '../../Filters.WBSps.ca/web/M462A';
import { M462 } from '../../Filters.WBSps.ca/web/M462';
import { M466 } from '../../Compressor.WBSps.ca/web/M466';
import { m466m } from '../../Compressor.WBSps.ca/web/M466M';
import { filtId as eqId, faders } from './faders';
import { names as chTapes, chName } from './M470F';
import { maskingTape, tapeStore, type TapeStore } from '../../src/modules/masking-tape';
import { inY } from '../../Filters.WBSps.ca/web/kit';
import { channelsHtml, channelsClick, consoleViews } from '../../Channels.WBSps.ca/web/channels';

/** the sub-groups' names, the tapes on the M473s (summing.ts keeps the same store, xtm.summing) */
const sgTapes = tapeStore('xtm.summing');
const sgName = (g: number) => { const l = faders.group(g).label; return l ? l.toUpperCase().slice(0, 12) : `GROUP ${g}`; };

/** An EQ face with a piece of masking tape in the gap above its EQ IN row (user, 2026-12-10: "the EQ need masking tape
 *  as well that follows the channel", "and sub group names"): the same tape as its channel's (or sub-group's), so
 *  writing on either writes on both. */
const taped = (f: InsertFace, store: TapeStore, id: string, fallback: () => string, ch = 0): InsertFace => {
  const p = f.panel!;
  // a channel's EQ: ROUTER and FADER keys left of the LF gain, the triangle's other two corners (user, 2026-12-10:
  // "router and fader on the eq", "it is a triangle now")
  const nav = ch ? [{ kind: 'html' as const, key: 'nav', at: [+(p.w * 0.24).toFixed(2), inY(p) + 20] as [number, number], w: +(p.w * 0.36).toFixed(2) }] : [];
  return {
    ...f, tapes: store, tapeMax: 16,
    panel: { ...p, items: [...p.items, { kind: 'html', key: 'tape', at: [p.w / 2, inY(p) + 9], w: p.w - 8 }, ...nav] },
    html: (s) => ({
      ...(f.html?.(s) ?? {}), tape: maskingTape(store, id, fallback(), { cls: 'ir-tape' }),
      ...(ch ? { nav: `<div class="ceq-nav"><button type="button" class="mf-turn" data-ceq-to="fadersroute" data-ceq-ch="${ch}" title="ROUTER: this channel's routing (M470R)">ROUTER</button><button type="button" class="mf-turn" data-ceq-to="faders" data-ceq-ch="${ch}" title="FADER: this channel's fader (M470F)">FADER</button></div>` } : {}),
    }),
  };
};

/** the console's banks of eight, each its EQ model: 1-24 the placement's, 25-48 the user's own (filtId: copies .51 …) */
const BANKS: [InsertFace, number][] = [[M462B, 1], [M462A, 9], [M462, 17], [M462B, 25], [M462A, 33], [M462, 41]];
/** sub-group n's EQ and compressor ids */
export const groupEqId = (g: number) => `M462B.${30 + g}`;
export const groupCompId = (g: number) => `M466.${30 + g}`;

const CH = [1, 2, 3, 4, 5, 6, 7, 8];
export const CONSOLE_EQ_FACES: InsertFace[] = BANKS.flatMap(([f, from], b) =>
  CH.map((k) => ({
    ...taped({ ...f, id: eqId(from + k - 1), rackBreak: b > 0 && k === 1 }, chTapes, String(from + k - 1), () => chName(from + k - 1), from + k - 1),
    // each bank's eight EQs then its CHANNELS module, as in the FADER ROUTE rack (user, 2026-12-12: "the channel and eq
    // selectors with the EQ as well"): its banks, then ROUTE · EQ (lit) · FADER
    ...(k === CH.length ? { after: () => channelsHtml(b, consoleViews('consoleeq')) } : {}),
  })));

export const SUMMING_FX_FACES: InsertFace[] = [
  ...CH.map((g) => taped({ ...M462B, id: groupEqId(g) }, sgTapes, String(g), () => sgName(g))),
  ...CH.flatMap((g): InsertFace[] => [{ ...M466, id: groupCompId(g), rackBreak: g === 1 || g === 5 }, m466m(groupCompId(g), { store: sgTapes, id: String(g), fallback: () => sgName(g) })]),
];

export class ConsoleEqView {
  constructor(private el: HTMLElement) {}
  build(): this {
    new InsertRack(this.el, CONSOLE_EQ_FACES, 'CEQ').build();
    // ROUTER / FADER on a channel's EQ: that rack in this one's place, on the channel's bank
    this.el.addEventListener('click', (e) => {
      if (channelsClick(e, 'consoleeq')) return; // CHANNELS: the console banked, or this rack turned
      const k = (e.target as HTMLElement).closest<HTMLElement>('[data-ceq-to]');
      if (!k) return;
      e.stopPropagation();
      const bank = Math.floor((+k.dataset.ceqCh! - 1) / 8);
      window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: 'consoleeq', to: k.dataset.ceqTo, page: bank, bank } }));
    }, true);
    return this;
  }
}

export class SummingFxView {
  constructor(private el: HTMLElement) {}
  build(): this {
    new InsertRack(this.el, SUMMING_FX_FACES, 'SFX').build();
    return this;
  }
}
