/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * A fader strip's meter, by theme (user, 2026-12-09: "in the Ward Beck.ca mode and the Mccurdy.ca mode these Vertical
 * vu meters should be the vertical vu needle meter... and into the other views .com and mxl it should be a bar graph
 * from ams81"):
 *
 *   Ward-Beck.ca, McCurdy.ca   one vertical VU (the M466M / M467 movement, its one size: 22 × 80 mm on a 55.49 mm
 *                              panel), the loudest of the strip's channels (0 VU = −18 dBFS); the fader moves over
 *   the others                 the AMS-81's bars: a micro POD-22 bar per channel (Pod22Rack8 in `[data-meter-ch]` slots)
 *
 * Both are drawn; the theme's CSS shows one (css/themes/wbs-ca.css and mccurdy-ca.css set `--strip-meter: vu` and show
 * `.strip-vu`) and only the one shown is driven, every frame.
 */

import { Pod22Rack8 } from '../../POD22.WBSps.ca/web/pod22-micro';
import { installKnobDefs, moveVane, vuMeterSvg } from '../../src/modules/insert-rack';

/** the bars' slots, one per channel (`cls`: the host's own classes) */
export const stripBars = (channels: number, cls: string, title = ''): string =>
  `<div class="${cls} strip-bars"${title ? ` title="${title}"` : ''}>${Array.from({ length: Math.max(1, channels) }, (_, i) => `<div class="wr-mix-meter" data-meter-ch="${i}"></div>`).join('')}</div>`;

/** the vertical VU */
export const stripVu = (): string => `<div class="strip-vu ir-vu" aria-hidden="true">${vuMeterSvg()}</div>`;

/** whether the theme shows the VU (its CSS says, read again when the body's classes change) */
let vu: boolean | null = null;
const vuTheme = (): boolean => {
  if (vu === null) {
    vu = getComputedStyle(document.body).getPropertyValue('--strip-meter').trim() === 'vu';
    new MutationObserver(() => { vu = null; }).observe(document.body, { attributes: true, attributeFilter: ['class'] });
  }
  return vu;
};

interface Strip { key: string; rack: Pod22Rack8 | null; needle: Element | null; vu: HTMLElement | null; mod: HTMLElement }

/** Every strip's meter under a root, after a render: `[data-strip-meter="<key>"]` holds `.strip-bars` and `.strip-vu`. */
export class StripMeters {
  private strips: Strip[] = [];
  private ro: ResizeObserver | null = null;

  /** after each render of `root` */
  bind(root: HTMLElement): void {
    installKnobDefs();
    this.strips = [...root.querySelectorAll<HTMLElement>('[data-strip-meter]')].map((m) => {
      const bars = m.querySelector<HTMLElement>('.strip-bars');
      const vuEl = m.querySelector<HTMLElement>('.strip-vu');
      return { key: m.dataset.stripMeter!, rack: bars ? new Pod22Rack8(bars) : null, needle: vuEl?.querySelector('.ir-vu-needle') ?? null, vu: vuEl, mod: m.closest<HTMLElement>('.wbs-mod') ?? m };
    });
    this.size();
    if (!this.ro) { this.ro = new ResizeObserver(() => this.size()); this.ro.observe(root); }
  }

  /** the VU's one size: 22 / 55.49 of the module's panel wide, 80 / 55.49 tall */
  private size(): void {
    // every width read first, then every size written: one layout, not one per strip (a placement change, 2026-12-10:
    // 0.4 s of layouts here); a strip at the width it had is left alone
    const ws = this.strips.map((s) => {
      if (!s.vu) return 0;
      const cs = getComputedStyle(s.mod);
      return s.mod.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
    });
    this.strips.forEach((s, i) => {
      const w = ws[i]!;
      if (w <= 0 || s.mod.dataset.vuW === String(w)) return;
      s.mod.dataset.vuW = String(w);
      s.mod.style.setProperty('--strip-vu-w', `${((w * 22) / 55.49).toFixed(1)}px`);
      s.mod.style.setProperty('--strip-vu-h', `${((w * 80) / 55.49).toFixed(1)}px`);
    });
  }

  /** a frame: `levels(key)` the strip's channels in dBFS, null when there is no TAP */
  paint(levels: (key: string) => number[] | null): void {
    const needle = vuTheme();
    for (const s of this.strips) {
      const lv = levels(s.key);
      if (needle) {
        if (s.needle) moveVane(s.needle, lv && lv.length ? Math.max(...lv) + 18 : -30);
      } else s.rack?.render(lv ? { peak: lv, rms: lv } : null);
    }
  }
}
