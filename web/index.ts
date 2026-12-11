/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The CONSOLE: 24 M470F fader modules (M470F.ts) in three racks of eight, each with two pages, FADER and
 * ROUTE; each FADERS rack ends with a CHANNELS module (Channels.WBSps.ca) to bank the console. faders.ts is the TAP client
 * (Faders.WBSps.ca/rust → /api/faders). Without the TAP: dim.
 */

import { patchRack } from '../../src/modules/rack-patch';
import { StripMeters } from './strip-meter';
import { racks } from '../../src/audio/engine/racks';
import { shownFrames, isShown, onShown } from '../../src/modules/visible-loop';
import { faders, CHANNELS, SUBS, faderDb, FADER_OFF } from './faders';

import { m470fHtml, auxRot, sensRot, names, levelOf, pgPos, depthOf, panOf, pushOf, pullOf, tapeStack, setTapeStack, stackSource } from './M470F';
import { placement, placementLive, onPlacement, type PlaceLink } from '../../src/modules/venue/current';
import { onState } from '../../src/state/statebase';
import { installPgDefs } from '../../src/modules/pg-fader';
import { editTape, tapeBusy } from '../../src/modules/masking-tape';
import { micPanelHtml, paintMicPanel, micClick, loadMics, tickMic, micPress, anyMic } from './mic-panel';
import { channelsHtml, bankClick, bankOf, viewKeyClick, BANK } from '../../Channels.WBSps.ca/web/channels';

/** the FADER ROUTE rack's CHANNELS module: its banks, then the rack's views (ROUTE lit, EQ, FADER) */
const ROUTE_VIEWS = [
  { label: 'ROUTE', title: 'ROUTE: this rack, the bank routing (M470R)', on: true, to: 'fadersroute' },
  { label: 'EQ', title: 'EQ: this rack, the bank equalizers', on: false, to: 'consoleeq' },
  // FADER: this rack to the bank's faders, the console's triangle ROUTE · EQ · FADER (user, 2026-12-10: "this is
  // missing the FADER in the M470B")
  { label: 'FADER', title: 'FADER: this rack, the bank faders (M470F)', on: false, to: 'faders' },
];

export class FadersView {
  /** the channels turned over from the rack's own page (FADER here, ROUTE in the ROUTE rack) */
  private route = new Set<number>();
  private held = false;      // a fader or knob in the hand: not drawn over
  private stamp = -1;
  private last = new Map<string, number>(); // the last send a control, ~15 a second
  /** the channel whose microphone is open (hold the M470R's model number), null: the rack */
  private mic: number | null = null;
  private holdTimer = 0;
  /** `routeRack`: the FADERS ROUTE rack, every M470F on its ROUTE page (user, 2026-12-06: "When the faders are on the
   *  bottom the routing should open up top", "and visa versa") */
  constructor(private el: HTMLElement, private routeRack = false) {}

  build(): this {
    faders.onChange(() => this.renderSoon());
    faders.watch(this.el);
    racks.onChange(() => this.renderSoon());
    racks.watch(this.el);
    // channel n = the placement's position n: its name and level, the placement polled while the faders show
    this.follow();
    onPlacement(() => this.follow());
    // a name or a tape changed in another window (the statebase)
    // only the faders' own keys, the placement's and names (user, 2026-12-10: "when i let go of a fader things get
    // slow": every statebase change rebuilt all the strips)
    onState((k) => /^xtm\.(faders|placement)|names/.test(k), () => this.renderSoon());
    this.fromAddress();
    this.render();
    window.addEventListener('hashchange', () => this.fromAddress());
    window.addEventListener('xtm-address', () => this.fromAddress());
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && this.mic !== null && this.el.offsetParent !== null) this.openMic(null); });
    this.el.addEventListener('pointerdown', (e) => { if (this.mic === null || !micPress(e, this.el, this.mic)) this.hold(e); });
    this.el.addEventListener('change', (e) => {
      const t = (e.target as HTMLElement).closest<HTMLSelectElement>('select[data-mf-ch]');
      if (t) faders.set({ ch: +t.dataset.mfCh!, flow: t.value });
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (r) this.send(r, true);
    });
    this.el.addEventListener('input', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (r) this.send(r, false);
    });
    this.el.addEventListener('pointerdown', (e) => { if ((e.target as HTMLElement).closest('input[data-mf]')) this.held = true; });
    // let go: rebuilt only if a rebuild was held back while the fader moved (render() returned early)
    window.addEventListener('pointerup', () => { if (this.held) { this.held = false; if (this.owed) this.render(); } });
    // a rack off screen is drawn again when it next shows, once, not on each word that comes while it is hidden
    onShown(this.el, (on) => { if (on && this.owed) this.render(); });
    this.el.addEventListener('dblclick', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-mf]');
      if (!r) return;
      r.value = r.dataset.mf!.startsWith('aux') ? '-60' : r.dataset.mf === 'lvl' ? '1' : '0'; // PAN, PUSH, PICK centre
      this.send(r, true);
    });
    this.el.addEventListener('click', (e) => {
      if (bankClick(e)) return; // CHANNELS: the console to another bank
      // CHANNELS on the FADER ROUTE rack: ROUTE / EQ, the rack to the bank's EQ
      const bk = (e.target as HTMLElement).closest<HTMLElement>('.mf-banks')?.dataset.mfBank;
      if (bk !== undefined && viewKeyClick(e, this.routeRack ? 'fadersroute' : 'faders', +bk)) return;
      if ((e.target as HTMLElement).closest('[data-deep-close]')) { this.openMic(null); return; }
      if (this.mic !== null && micClick(e, this.mic, () => this.render())) return;
      const nm = (e.target as HTMLElement).closest<HTMLElement>('.mf-name[data-mtape]');
      if (nm) {
        e.stopPropagation();
        const ch = +(nm.dataset.mfName ?? 0);
        editTape(nm, names, () => this.render(), 16, ch && tapeStack(ch).length ? () => { setTapeStack(ch, []); } : undefined);
        return;
      }
      // a strip of an old tape: back to that source (its tape comes back on top: stackSource)
      const back = (e.target as HTMLElement).closest<HTMLElement>('[data-mf-back]');
      if (back) { e.stopPropagation(); if (faders.online) faders.set({ ch: +back.dataset.mfBack!, flow: back.dataset.mfBackFlow ?? '' }); return; }
      const b = (e.target as HTMLElement).closest<HTMLElement>('[data-mf-key]');
      const mod = b?.closest<HTMLElement>('[data-mf-mod]');
      if (!b || !mod) return;
      const n = +mod.dataset.mfMod!, k = b.dataset.mfKey!, c = faders.ch(n);
      if (k === 'mic') { this.openMic(this.mic === n ? null : n); return; } // TRANSDUCER: the microphone panel
      if (k === 'eq') {
        window.dispatchEvent(new CustomEvent('xtm-rack-swap', { detail: { from: this.routeRack ? 'fadersroute' : 'faders', to: 'consoleeq', page: Math.floor((n - 1) / 8) } }));
        return;
      }
      if (k === 'page') {
        // only that channel turns over (user, 2026-12-09: "when a fader or router is push only that channel should show
        // up as a router the whole pannel should not change"): in either rack, never the other rack opened or closed
        if (!this.route.delete(n)) this.route.add(n);
        this.render();
        return;
      }
      if (!faders.online) return;
      // a wink key winks as it is pressed, through the re-draws that follow (render)
      if (b.classList.contains('mf-wink')) this.winked = { n, k, at: performance.now() };
      const sub = /^sub(\d)$/.exec(k), pre = /^pre(\d)$/.exec(k), aon = /^aon(\d)$/.exec(k);
      if (k === 'on' || k === 'm1' || k === 'm2') faders.set({ ch: n, [k]: !c[k] });
      else if (k === 'solo') faders.set({ ch: n, solo: !c.solo });
      else if (k === 'ins') faders.set({ ch: n, ins: !c.ins });
      else if (sub) { const subs = Array.from({ length: SUBS }, (_, i) => !!c.subs[i]); subs[+sub[1] - 1] = !subs[+sub[1] - 1]; faders.set({ ch: n, subs }); }
      else if (aon) faders.set({ ch: n, aux: +aon[1], on: c.aux[+aon[1] - 1].on === false });
      else if (pre) faders.set({ ch: n, aux: +pre[1], pre: !c.aux[+pre[1] - 1].pre });
      this.render();
    });
    shownFrames(this.el, () => this.paint());
    return this;
  }

  /** A fader, pan or AUX knob moved: drawn at once, sent ~15 a second (and on letting go). */
  private send(r: HTMLInputElement, now: boolean): void {
    // the fader's range is where the cap sits (0 … 1), its level read off the P&G taper (faders.ts faderDb)
    const n = +r.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!, k = r.dataset.mf!, v = k === 'lvl' ? faderDb(+r.value) : +r.value;
    if (k === 'lvl') r.closest<HTMLElement>('.pgf')?.style.setProperty('--pos', r.value);
    else if (k === 'pan' || k === 'push') r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${v * 135}deg`);
    else if (k === 'pull') r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${v * 135}deg`);
    else r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${k === 'sens' ? sensRot(v) : auxRot(v)}deg`);
    const id = `${n}:${k}`, t = performance.now();
    if (!now && t - (this.last.get(id) ?? 0) < 66) return;
    this.last.set(id, t);
    const aux = /^aux(\d)$/.exec(k);
    if (k === 'lvl') {
      faders.set({ ch: n, level_db: v });
      placement()?.setLevel(n, v <= FADER_OFF ? -60 : v);
    }
    else if (k === 'pan' || k === 'push') {
      faders.set({ ch: n, [k]: v });
      // the placement's position n moves with them (x, its depth)
      const p = placement();
      if (p) { const [x, y] = p.xy(n); p.setXY(n, k === 'pan' ? v : x, k === 'push' ? depthOf(v)! : y); }
    } else if (k === 'pull') { faders.set({ ch: n, pull: v }); placementLive()?.setZ?.(n, -v); }
    else if (aux) faders.set({ ch: n, aux: +aux[1], level_db: v });
    else if (k === 'sens') faders.set({ ch: n, sens_db: v });
  }

  /** The placement on the map followed: polled while this rack shows, drawn again on its word (names). */
  private followed: PlaceLink | null = null;
  private unwatch: (() => void) | null = null;
  private follow(): void {
    const p = placement();
    if (p !== this.followed) {
      this.unwatch?.();
      this.followed = p;
      this.unwatch = p?.watch(this.el) ?? null;
    }
    this.renderSoon();
  }
  /** one rebuild a frame, however many asked (a placement change asked three: its pick, its poll, the statebase) */
  private soon = 0;
  private renderSoon(): void { if (!this.soon) this.soon = requestAnimationFrame(() => { this.soon = 0; this.render(); }); }

  /** Hold an M470R's model number 0.6 s: its microphone opens over the rack (or closes). */
  private hold(e: PointerEvent): void {
    const model = (e.target as HTMLElement).closest<HTMLElement>('.mf-route > .wbs-mod-top > span:last-child');
    const n = model?.closest<HTMLElement>('[data-mf-mod]')?.dataset.mfMod;
    if (!model || !n || e.button !== 0) return;
    model.classList.add('ir-holding');
    const stop = () => { window.clearTimeout(this.holdTimer); model.classList.remove('ir-holding'); };
    this.holdTimer = window.setTimeout(() => { stop(); this.openMic(this.mic === +n ? null : +n); }, 600);
    model.addEventListener('pointerup', stop, { once: true });
    model.addEventListener('pointerleave', stop, { once: true });
    model.addEventListener('pointercancel', stop, { once: true });
  }

  /** Open channel n's microphone (null: back to the rack); its address #<view>/<skin>/m470r.<n> as the deep settings'. */
  private openMic(n: number | null): void {
    this.mic = n;
    this.render();
    const [view = '', skin = ''] = location.hash.slice(1).split('/');
    const id = n === null ? '' : n === 1 ? 'm470r' : `m470r.${n}`;
    const want = `#${view}${skin || id ? `/${skin}` : ''}${id ? `/${id}` : ''}`;
    if (view && location.hash !== want) history.replaceState(null, '', `${location.pathname}${location.search}${want}`);
  }

  /** The address's M470R (#mix/mxl/m470r.3), if it is this rack's view: its microphone open, else closed. */
  private fromAddress(): void {
    const [view = '', , named = ''] = location.hash.slice(1).split('/');
    const mine = view === (this.routeRack ? 'fadersroute' : 'faders');
    const m = /^m470r(?:\.(\d+))?$/i.exec(named);
    const want = m ? +(m[1] ?? 1) : null;
    if (want !== null && (!mine || want < 1 || want > CHANNELS)) return;
    if (want !== this.mic && (want !== null || !named)) { this.mic = want; this.render(); }
  }

  private render(): void {
    installPgDefs();
    if (anyMic()) loadMics(() => this.render()); // the scribble strips' mic sketches (once: loadMics keeps it)
    if (this.held || tapeBusy(this.el)) { this.owed = true; return; }
    // (#66: FADER ROUTE behind FADERS redrew with it, on every word the TAP sent while it opened)
    if (this.built && this.mic === null && !isShown(this.el)) { this.owed = true; return; }
    this.owed = false;
    if (this.mic !== null) {
      // the M470R in the rack's first place, its microphone over the rest (as a module's deep settings)
      const n = this.mic;
      loadMics(() => this.render());
      this.built = '';
      this.el.innerHTML = `<div class="wbs-bay mf-bay ir-deep-on">${m470fHtml(n, true)}${micPanelHtml(n)}</div>`;
      paintMicPanel(this.el, n);
      this.meters.bind(this.el);
      this.stamp = -1;
      return;
    }
    // a channel on a new source: a new tape over the old (M470F.ts stackSource)
    if (faders.online) for (let i = 1; i <= CHANNELS; i++) stackSource(faders.ch(i));
    // each FADERS bank ends with its CHANNELS module (Channels.WBSps.ca), in the room its rack of ten leaves
    const mods = Array.from({ length: CHANNELS }, (_, i) => m470fHtml(i + 1, this.routeRack !== this.route.has(i + 1))
      + (((i + 1) % BANK === 0 || i + 1 === CHANNELS) ? channelsHtml(bankOf(i + 1), this.routeRack ? ROUTE_VIEWS : []) : '')).join('');
    // the same rack as last time (a placement's poll asks every second): nothing rebuilt (#66, a trace 2026-12-11: the
    // whole rack rebuilt and fitted again each poll, ~0.3 s a time)
    const html = `<div class="wbs-bay mf-bay">${mods}</div>`;
    if (html === this.built && this.el.querySelector('.mf-bay')) return;
    this.built = html;
    // only the modules that changed are drawn again (src/modules/rack-patch.ts)
    patchRack(this.el, html);
    this.meters.bind(this.el);
    this.stamp = -1;
    // the key just pressed carries on its wink where it was (faders.css .mf-wink-now)
    const w = this.winked, t = w ? performance.now() - w.at : 1e9;
    if (w && t < 600) {
      const el = this.el.querySelector<HTMLElement>(`[data-mf-mod="${w.n}"] .mf-wink[data-mf-key="${w.k}"]`);
      if (el) { el.classList.add('mf-wink-now'); el.style.setProperty('--wink-t', `${-t}ms`); }
    } else this.winked = null;
  }
  private winked: { n: number; k: string; at: number } | null = null;
  /** the rack's HTML as last built */
  private built = '';
  /** a rebuild asked for while a fader was held */
  private owed = false;

  /** Each frame the rack shows and the TAP spoke: the meter bars (0 at the top = 0 dBFS, the foot −60). */
  private lastFrame = 0;
  private paint(): void {
    const now = performance.now();
    if (this.mic !== null) tickMic(this.el, this.mic, this.lastFrame ? (now - this.lastFrame) / 1000 : 0);
    this.lastFrame = now;
    // the placement's levels as they move (dragged on the map): the caps follow, not the one in the hand
    // every value as the TAP has it, so two windows on one TAP mirror each other (user, 2026-12-09: "say i have two
    // windows... and one local core... they should be mirrored no?"): caps, PAN / PUSH, PICK, SENS and the AUX knobs
    if (!this.held) {
      this.el.querySelectorAll<HTMLInputElement>('[data-mf-mod] input[data-mf]').forEach((r) => {
        const k = r.dataset.mf!, c = faders.ch(+r.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!), aux = /^aux(\d)$/.exec(k);
        const v = k === 'pull' ? pullOf(c) : k === 'sens' ? c.sens_db ?? 0 : aux ? c.aux[+aux[1] - 1]?.level_db : undefined;
        if (v === undefined || +r.value === v) return;
        r.value = String(v);
        r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${k === 'pull' ? v * 135 : k === 'sens' ? sensRot(v) : auxRot(v)}deg`);
      });
    }
    if (!this.held) {
      this.el.querySelectorAll<HTMLElement>('[data-mf-mod] .pgf.mf-pg').forEach((g) => {
        const n = +g.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!, at = pgPos(levelOf(faders.ch(n))).toFixed(3);
        if (g.style.getPropertyValue('--pos') !== at) {
          g.style.setProperty('--pos', at);
          const r = g.querySelector<HTMLInputElement>('input[data-mf="lvl"]');
          if (r) r.value = at;
        }
      });
      // PAN and PUSH where the position stands (dragged on the map)
      this.el.querySelectorAll<HTMLInputElement>('[data-mf-mod] input[data-mf="pan"], [data-mf-mod] input[data-mf="push"]').forEach((r) => {
        const c = faders.ch(+r.closest<HTMLElement>('[data-mf-mod]')!.dataset.mfMod!), v = r.dataset.mf === 'pan' ? panOf(c) : pushOf(c), rot = `${(v * 135).toFixed(1)}deg`;
        const k = r.closest<HTMLElement>('.wr-pan');
        if (k && k.style.getPropertyValue('--rot') !== rot) { k.style.setProperty('--rot', rot); r.value = String(v); }
      });
    }
    // the strips' meters every frame (the VU's vane and the bars' ballistics are their own)
    this.meters.paint((k) => (faders.online ? faders.ch(+k).dbfs : null));
    if (faders.stamp === this.stamp) return;
    this.stamp = faders.stamp;
  }
  /** each strip's meter, by theme (strip-meter.ts) */
  private meters = new StripMeters();
}
