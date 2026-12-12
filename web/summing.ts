/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The SUMMING tab (MIX): eight M473 sub-group modules (user, 2026-12-09: "there is also a need for a summing tab. this
 * means there is M473 module needed", "this is a sub group module summing point", "busses can be however big into a
 * sub group", "it can route to the masters and auxes"). The TAP sums (Faders.WBSps.ca/rust, /api/faders {group}).
 *
 * Each M473 n takes the console's SUB n directly, in the TAP's own mix (user, 2026-12-09: "the M473 should be getting
 * their inputs from the console busses", "as direct as possible": never out to the network and back). Top to foot: the
 * red selector (SUB n alone, or a flow of any width summed in beside it: the placement's mix, a PRE-MIX bus …; never
 * the rack's own outputs), M1 · M2 onto the masters (folded to stereo: 4.0 and 5.1 by the ITU fold), the
 * four AUX sends as the M470R's (ON, PRE / PST, level; off its mono sum), the P&G fader with a meter bar per channel,
 * ON with the INSERT key beside it (its return patched in the INPUTS router, INS SG n), and its masking tape. Sub-group 1 starts on the placement's mix.
 */

import { patchRack } from '../../src/modules/rack-patch';
import { ELMA_KNOB } from '../../WebRouter/src/ams81';
import { StripMeters, stripBars, stripVu } from './strip-meter';
import { PG_CAP, installPgDefs, pgCapAttr } from '../../src/modules/pg-fader';
import { squareVuSvg, moveDial, SQVU_DEFS } from '../../src/modules/square-vu';
import { racks } from '../../src/audio/engine/racks';
import { flowOptions } from '../../src/modules/flow-options';
import { shownFrames, drawWhenShown } from '../../src/modules/visible-loop';
import { maskingTape, tapeStore, editTape, tapeBusy } from '../../src/modules/masking-tape';
import { placement } from '../../src/modules/venue/current';
import { onState } from '../../src/state/statebase';
import { faders, GROUPS, FADER_OFF, AUX_OFF, AUX_MAX, faderDb, type Group } from './faders';
import { esc, pgPos, auxRot, MF_SCALE, key, wink, winkKey, winkRow, dB, insKey, insRx } from './M470F';

/** the sub-groups' names on their tapes, kept in this browser */
const names = tapeStore('xtm.summing');
/** the M479's AUX tapes (user, 2026-12-10: "masking tape below the aux silk") */
const auxNames = tapeStore('xtm.summing.aux');

/** the rack's own outputs (a loop; SUB n is already wired in directly) are never offered */
const ownOut = (id: string) => /^wbs-faders-(master|sub|aux|s\d|a\d)$/.test(id) || /^wbs-faders-g?(filt|comp|ins)-/.test(id);

function pick(g: Group): string {
  const { attr, opts } = flowOptions('summing', (f) => ownOut(f.id), g.flow);
  const lost = g.flow && !racks.flows.some((f) => f.id === g.flow) ? `<option value="${esc(g.flow)}" selected>${esc(g.label || g.flow)}</option>` : '';
  return `<select class="ir-rx-pick mf-pick"${attr} data-sg-group="${g.group}" data-dm-cols="8" data-dm-rows="2" aria-label="${esc(`SUB GROUP ${g.group}: SUB ${g.group} direct, plus a flow`)}" title="${esc(`SUB ${g.group} comes in directly; pick a flow to sum in beside it`)}"${faders.online ? '' : ' disabled title="Start the Ward-Beck Audio Tap: it does the summing"'}><option value="">${faders.online ? `SUB ${g.group}` : 'no TAP'}</option>${lost}${opts}</select>`;
}

/** the bus's meter beside the fader (user, 2026-12-09: "these meter should be the ams81 ones"): a micro POD-22 bar per
 *  channel, however many, or in the .ca themes the vertical VU (strip-meter.ts) */
const meterOf = (g: Group, title: string) => stripBars(g.channels, 'mf-bars sg-bars sg-p22', title) + stripVu();

export function m473Html(n: number): string {
  const g = faders.group(n);
  const aux = g.aux.map((a, i) => `<div class="mf-aux">
      ${winkKey(`data-mf-key="aon${i + 1}"`, a.on !== false, 'green', 'ON', `AUX ${i + 1} ON`)}
      ${winkKey(`data-mf-key="pre${i + 1}"`, a.pre, 'amber', a.pre ? 'PRE' : 'PST', `AUX ${i + 1}: PRE (lit) before the fader, PST after it`)}
      <div class="wr-pan mf-auxknob" style="--rot:${auxRot(a.level_db)}deg">${ELMA_KNOB}
        <input type="range" class="wr-mix-pan" data-mf="aux${i + 1}" min="${AUX_OFF}" max="${AUX_MAX}" step="0.5" value="${a.level_db}" aria-label="${esc(`AUX ${i + 1} send`)}" title="${esc(`AUX ${i + 1} ${dB(a.level_db, AUX_OFF)}`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl">${i + 1}</span>
    </div>`).reverse().join('');
  const width = g.channels ? `${g.channels} CH` : '';
  const rx = insRx('sg', n, g); // its INSERT return in the bottom screw
  return `<section class="wbs-mod mf-mod sg-mod${faders.online ? '' : ' ir-idle'}${rx.cls}" data-mf-mod="${n}" aria-label="${esc(`M473 sub group ${n}`)}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M473</span></div>
    <div class="mf-page sg-page">
      <!-- INSERT and CH ON over the screen, the AUXes on the right over the meter, the fader the whole height, the meter
           and the tape at the foot (user, 2026-12-10: "i would like the fader larger here. aux move to the right above the
           meter. meter and masking downward... ch on and insert above the dot matrix screen") -->
      <div class="mf-foot-keys sg-top">
        ${insKey(g, `INS SG ${n}`)}
        <button type="button" class="wr-chon${g.on ? ' lit' : ''}" data-mf-key="on" aria-pressed="${g.on}" title="ON"${faders.online ? '' : ' disabled'}><span>ON</span></button>
      </div>
      ${pick(g)}
      <div class="mf-winks">${winkRow('M1', wink('data-mf-key="m1"', g.m1, 'MASTER 1 (left)', true), wink('data-mf-key="m2"', g.m2, 'MASTER 2 (right)', 'green'), 'M2')}</div>
      <div class="mf-fm sg-fm" data-strip-meter="${n}">
        <div class="mf-auxes sg-auxes"><span class="sg-aux-hd">AUX</span>${aux}</div>
        <div class="pgf mf-pg"${pgCapAttr(names.col[String(n)])} style="--pos:${pgPos(g.level_db)}">${MF_SCALE}<i class="pgf-slot" aria-hidden="true"></i>${PG_CAP}
          <input type="range" class="pgf-range" data-mf="lvl" min="0" max="1" step="0.001" value="${pgPos(g.level_db).toFixed(3)}" aria-label="${esc(`group ${n} level`)}" title="${esc(`Level ${dB(g.level_db, FADER_OFF)} (bottom = off; double-click: 0 dB, the top)`)}"${faders.online ? '' : ' disabled'}></div>
        ${meterOf(g, esc(width))}
      </div>
    </div>
    ${maskingTape(names, String(n), g.label ? g.label.toUpperCase().slice(0, 12) : `GROUP ${n}`, { cls: 'mf-name', attrs: ` data-sg-name="${n}"` })}
    <div class="wbs-mod-does">SUB GROUP</div>
    ${rx.html}
  </section>`;
}

/** The M479 (user, 2026-12-09: "aux 1234 need an M479 aux summing module"): AUX 4 … 1, each a square VU over its ON
 *  and LEVEL, the silk, then a masking tape to name it (user, 2026-12-10: "above the channel knobs should be square vu
 *  meters. and masking tape below the aux silk"), after the sum (TAP: Faders.WBSps.ca/rust, /api/faders {aux_master}). */
export function m479Html(): string {
  const rows = [4, 3, 2, 1].map((n) => {
    const a = faders.s.aux_masters[n - 1] ?? { level_db: 0, on: true };
    return `<div class="sg-auxm">
      <div class="sg-auxvu" data-am-vu="${n - 1}">${squareVuSvg(undefined, 'crop')}</div>
      ${winkKey(`data-mf-key="am${n}"`, a.on, 'green', 'ON', `AUX ${n} ON`)}
      <div class="wr-pan mf-auxknob" style="--rot:${auxRot(a.level_db)}deg">${ELMA_KNOB}
        <input type="range" class="wr-mix-pan" data-mf="am${n}" min="${AUX_OFF}" max="${AUX_MAX}" step="0.5" value="${a.level_db}" aria-label="${esc(`AUX ${n} master`)}" title="${esc(`AUX ${n} ${dB(a.level_db, AUX_OFF)} (double-click: 0 dB)`)}"${faders.online ? '' : ' disabled'}></div>
      <span class="mf-lbl">AUX ${n}</span>
      ${maskingTape(auxNames, String(n), '', { cls: 'mf-name sg-auxtape', attrs: ` data-am-name="${n}"` })}
    </div>`;
  }).join('');
  return `<section class="wbs-mod mf-mod sg-mod sg-m479${faders.online ? '' : ' ir-idle'}" data-mf-mod="m479" aria-label="M479 aux summing">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M479</span></div>
    <div class="mf-page sg-auxms">${rows}</div>
    <div class="wbs-mod-does">AUX SUMMING</div>
  </section>`;
}

export class SummingView {
  private held = false;
  private stamp = -1;
  private last = new Map<string, number>();
  private seeded = false;

  constructor(private el: HTMLElement) {}

  build(): this {
    faders.onChange(() => this.render());
    faders.watch(this.el);
    racks.onChange(drawWhenShown(this.el, () => this.render()));
    racks.watch(this.el);
    onState((k) => /^xtm\.(faders|summing|placement)|names/.test(k), () => this.render()); // its own keys only
    this.render();
    this.el.addEventListener('change', (e) => {
      const t = (e.target as HTMLElement).closest<HTMLSelectElement>('select[data-sg-group]');
      if (t) faders.set({ group: +t.dataset.sgGroup!, flow: t.value });
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (r) this.send(r, true);
    });
    this.el.addEventListener('input', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (r) this.send(r, false);
    });
    this.el.addEventListener('pointerdown', (e) => { if ((e.target as HTMLElement).closest('input[data-mf]')) this.held = true; });
    for (const ev of ['pointerup', 'pointercancel'] as const) window.addEventListener(ev, () => { if (this.held) { this.held = false; if (this.owed) this.render(); } }); // let go: rebuilt only if one was held back
    this.el.addEventListener('dblclick', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (!r) return;
      r.value = r.dataset.mf!.startsWith('aux') ? '-60' : r.dataset.mf!.startsWith('am') ? '0' : '1';
      this.send(r, true);
    });
    this.el.addEventListener('click', (e) => {
      const nm = (e.target as HTMLElement).closest<HTMLElement>('.mf-name[data-mtape]');
      if (nm) { e.stopPropagation(); editTape(nm, nm.dataset.amName ? auxNames : names, () => this.render(), 16); return; }
      const b = (e.target as HTMLElement).closest<HTMLElement>('[data-mf-key]');
      const mod = b?.closest<HTMLElement>('[data-mf-mod]');
      if (!b || !mod || !faders.online) return;
      const am = /^am(\d)$/.exec(b.dataset.mfKey!);
      if (am) { const a = faders.s.aux_masters[+am[1] - 1]; faders.set({ aux_master: +am[1], on: !(a?.on ?? true) }); this.render(); return; }
      const n = +mod.dataset.mfMod!, k = b.dataset.mfKey!, g = faders.group(n);
      const pre = /^pre(\d)$/.exec(k), aon = /^aon(\d)$/.exec(k);
      if (k === 'on' || k === 'm1' || k === 'm2') faders.set({ group: n, [k]: !g[k] });
      else if (k === 'ins') faders.set({ group: n, ins: !g.ins });
      else if (aon) faders.set({ group: n, aux: +aon[1], on: g.aux[+aon[1] - 1].on === false });
      else if (pre) faders.set({ group: n, aux: +pre[1], pre: !g.aux[+pre[1] - 1].pre });
      this.render();
    });
    shownFrames(this.el, () => { this.paint(); this.paintMeters(); });
    return this;
  }

  /** a rebuild asked for while a fader was held */
  private owed = false;

  private send(r: HTMLInputElement, now: boolean): void {
    const n = +r.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!, k = r.dataset.mf!, v = k === 'lvl' ? faderDb(+r.value) : +r.value;
    const am = /^am(\d)$/.exec(k);
    if (am) {
      r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${auxRot(v)}deg`);
      const id = `m479:${k}`, t = performance.now();
      if (!now && t - (this.last.get(id) ?? 0) < 66) return;
      this.last.set(id, t);
      faders.set({ aux_master: +am[1], level_db: v });
      return;
    }
    if (k === 'lvl') r.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', r.value);
    else r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${auxRot(v)}deg`);
    const id = `${n}:${k}`, t = performance.now();
    if (!now && t - (this.last.get(id) ?? 0) < 66) return;
    this.last.set(id, t);
    const aux = /^aux(\d)$/.exec(k);
    if (k === 'lvl') faders.set({ group: n, level_db: v });
    else if (aux) faders.set({ group: n, aux: +aux[1], level_db: v });
  }

  private render(): void {
    installPgDefs();
    if (!document.getElementById('sqvu-defs')) document.body.insertAdjacentHTML('beforeend', SQVU_DEFS);
    if (this.held || tapeBusy(this.el)) { this.owed = true; return; }
    this.owed = false;
    // sub-group 1 starts on the placement's mix (once, in this browser)
    if (!this.seeded && faders.online && faders.s.groups.length) {
      this.seeded = true;
      let done = false;
      try { done = !!localStorage.getItem('xtm.summing.seeded'); localStorage.setItem('xtm.summing.seeded', '1'); } catch { /* none */ }
      const mix = placement()?.mix;
      if (!done && mix && !faders.group(1).flow) faders.set({ group: 1, flow: mix });
    }
    // only the modules that changed are drawn again (src/modules/rack-patch.ts)
    patchRack(this.el, `<div class="wbs-bay mf-bay sg-bay">${Array.from({ length: GROUPS }, (_, i) => m473Html(i + 1)).join('')}${m479Html()}</div>`);
    this.stamp = -1;
    this.meters.bind(this.el);
  }

  /** the meter bars, a bar per channel of each bus (0 dBFS at the top, the foot −60) */
  private paint(): void {
    if (faders.stamp === this.stamp) return;
    this.stamp = faders.stamp;
  }

  /** each sub group's meter every frame (strip-meter.ts: its own ballistics) */
  private meters = new StripMeters();
  private paintMeters(): void {
    this.meters.paint((k) => (faders.online ? faders.s.groups.find((x) => x.group === +k)?.dbfs ?? [] : null));
    // the M479's square VUs, off the TAP's aux bus (−20 dBFS = 0 VU)
    this.el.querySelectorAll<HTMLElement>('[data-am-vu]').forEach((v) => {
      const d = faders.online ? faders.s.buses.aux.dbfs[+v.dataset.amVu!] ?? -120 : -120, n = v.querySelector('.ir-vusq-needle');
      if (n) moveDial(n, d + 20);
    });
  }
}
