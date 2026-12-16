/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The meter of a fader strip, by theme.
 *
 * Why: the user asked for it (user, 2026-12-09: "in the Ward Beck.ca mode and the Mccurdy.ca mode these Vertical vu
 * meters should be the vertical vu needle meter... and into the other views .com and mxl it should be a bar graph
 * from ams81"). Used by M470F.ts, summing.ts and index.ts.
 *
 * - Ward-Beck.ca, McCurdy.ca: one vertical VU (the movement of the M466M / M467, in its one size: 22 × 80 mm on a
 *   55.49 mm panel). It shows the loudest channel of the strip (0 VU = −18 dBFS).
 * - The other themes: the bars of the AMS-81, one micro POD-22 bar for each channel (Pod22Rack8 in `[data-meter-ch]`
 *   slots).
 *
 * The strip draws both. The CSS of the theme shows one (css/themes/wbs-ca.css and mccurdy-ca.css set
 * `--strip-meter: vu` and show `.strip-vu`). Only the meter that shows moves, in each frame.
 */

import { Pod22Rack8 } from '../../src/meters/pod22';
import { installKnobDefs, moveVane, vuMeterSvg } from '../../src/modules/insert-rack';

/** Gives the slots of the bars, one for each channel (`cls`: the classes of the host). Why: Pod22Rack8 fills them. */
export const stripBars = (channels: number, cls: string, title = ''): string =>
  `<div class="${cls} strip-bars"${title ? ` title="${title}"` : ''}>${Array.from({ length: Math.max(1, channels) }, (_, i) => `<div class="wr-mix-meter" data-meter-ch="${i}"></div>`).join('')}</div>`;

/** Gives the vertical VU. Why: the .ca themes show it in place of the bars. */
export const stripVu = (): string => `<div class="strip-vu ir-vu" aria-hidden="true">${vuMeterSvg()}</div>`;

/** True when the theme shows the VU. The CSS tells it. The value is read again when the classes of the body change. */
let vu: boolean | null = null;
/** Tells if the theme shows the VU. Why: only the meter that shows moves. */
const vuTheme = (): boolean => {
  if (vu === null) {
    vu = getComputedStyle(document.body).getPropertyValue('--strip-meter').trim() === 'vu';
    new MutationObserver(() => { vu = null; }).observe(document.body, { attributes: true, attributeFilter: ['class'] });
  }
  return vu;
};

/** One strip meter: its key, its bars, the SVGs of bars that stretch (the M470R's), its needle, its VU and its module. */
interface Strip { key: string; rack: Pod22Rack8 | null; tall: HTMLCollectionOf<SVGSVGElement> | null; needle: Element | null; vu: HTMLElement | null; mod: HTMLElement }

/** The meters of each strip below a root, after a render: `[data-strip-meter="<key>"]` holds `.strip-bars` and
 *  `.strip-vu`. Why: the FADERS and SUMMING views move all their meters in one paint. */
export class StripMeters {
  private strips: Strip[] = [];
  private ro: ResizeObserver | null = null;

  /** Finds the meters below `root`. Call it after each render of `root`. */
  bind(root: HTMLElement): void {
    installKnobDefs();
    this.strips = [...root.querySelectorAll<HTMLElement>('[data-strip-meter]')].map((m) => {
      const bars = m.querySelector<HTMLElement>('.strip-bars');
      const vuEl = m.querySelector<HTMLElement>('.strip-vu');
      return { key: m.dataset.stripMeter!, rack: bars ? new Pod22Rack8(bars) : null, tall: bars?.classList.contains('mf-route-bars') ? bars.getElementsByTagName('svg') : null, needle: vuEl?.querySelector('.ir-vu-needle') ?? null, vu: vuEl, mod: m.closest<HTMLElement>('.wbs-mod') ?? m };
    });
    // The content box of each module comes from its ResizeObserver, after the layout of the page and before its paint.
    // Nothing is read from the page here (XTM#66: the first size() of a render forced approx. 0.5 s of layout on a page
    // with 100k elements).
    this.ro?.disconnect();
    this.ro = new ResizeObserver((es) => es.forEach((e) => this.size(e.target as HTMLElement, e.contentRect.width)));
    for (const st of this.strips) if (st.vu) this.ro.observe(st.mod);
  }

  /** Sets the one size of the VU: 22 / 55.49 of the panel of the module (its content box) wide, 80 / 55.49 tall. */
  private size(mod: HTMLElement, w: number): void {
    // Do nothing when the strip has the same width as before.
    if (w <= 0 || mod.dataset.vuW === String(w)) return;
    mod.dataset.vuW = String(w);
    mod.style.setProperty('--strip-vu-w', `${((w * 22) / 55.49).toFixed(1)}px`);
    mod.style.setProperty('--strip-vu-h', `${((w * 80) / 55.49).toFixed(1)}px`);
  }

  /** Moves each meter for one frame. `levels(key)`: the channels of the strip in dBFS, null when there is no TAP. */
  paint(levels: (key: string) => number[] | null): void {
    const needle = vuTheme();
    for (const s of this.strips) {
      const lv = levels(s.key);
      if (needle) {
        if (s.needle) moveVane(s.needle, lv && lv.length ? Math.max(...lv) + 18 : -30);
      } else {
        s.rack?.render(lv ? { peak: lv, rms: lv } : null);
        // The M470R's bars fill the height beside its keys (faders.css .mf-route-bars): only their height stretches. The
        // render draws the SVG, so the attribute is set after it.
        if (s.tall) for (const g of s.tall) if (!g.hasAttribute('preserveAspectRatio')) g.setAttribute('preserveAspectRatio', 'none');
      }
    }
  }
}
