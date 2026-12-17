# FADERS: the faders, the routing and the sub-groups of the console

Faders.WBSps.ca holds the faders of the Ward-Beck XTM console and the Tap plugin that mixes them.

- The XTM shows them under the footer's **CONSOLE** drop-up: **FADERS**, **FADER ROUTE**, **SUMMING**, **CONSOLE EQ**
  SUMMING FX and GCA.
- The Ward-Beck Audio Tap does the mix (`/api/faders`, crate `wbs-faders`).
- The user asked for it (user, 2026-12-06: "a rack of faders from the AMS81 … those should be called M470F for
  fader", "each should have two pages").

| Module | What it does |
|---|---|
| **M470F** (FADER page) | One channel: the input selector, CH ON, SOLO, PAN · PUSH · PICK, the P&G fader of the AMS-81 and the meter |
| **M470R** (ROUTE page) | The assigns of the same channel: M1 · M2, SUB 1 … 8, SENS, INSERT, TRANSDUCER and AUX 1 … 4 |
| **M473** | One sub-group: SUB n of the console plus a flow of any width, folded to stereo, onto the masters and the auxes |
| **M479** | The four AUX masters, each with a square VU |
| **M470G** | One GCA master: its fader turns all the channels on it up or down together. No audio goes through it |
| CONSOLE EQ | The EQ insert of each channel: M462B / M462A / M462, sixteen banks of eight |
| SUMMING FX | The EQ (M462B) and the compressor (M466 + M466M) of each sub-group |

## How to use

Start with the M470F: it makes the first sound. Then push ROUTE on it for the M470R, where the channel gets its buses.
SUMMING has the sub-groups and the AUX masters. GCA has the group faders: push the GCA key of a channel until it shows
the number of the GCA that you want. After GCA 8 the key goes back to none.

A fader at 15 is at unity: the sound goes through as it is. A fader at 0 is 15 dB louder. A double-click on a fader puts
it back to 15. The Ward-Beck.com look shows no numbers: there, unity is the line at REF.

## The channels

- Channels 1 … 128 are mono: the first channel of an MXL flow. Channel n is position n of the placement: its name,
  level, PAN, PUSH and PICK follow the map.
- Channels 25 … 128 are not placed (user, 2026-12-12: "channel 25-48 … not placed. just wild user specific usages").
- A channel costs nothing until a flow is assigned to it: the Tap wires its inserts and runs its DSP only while it has a
  flow.
- The signal path of a channel: SENSITIVITY → EQ → COMPRESSOR → INSERT → fader → the buses.
- The EQ of CH 1-8 is M462B.11 … .18, of 9-16 M462A.11 … .18, of 17-24 M462.11 … .18. CH 25-48 use the same models at
  .51 … .58. The COMPRESSOR of CH n is M466.n (CH 25-48: M466.51 … .74).
- CH 49-128 use copy 100 + n of both, and the EQ model goes round by bank: M462B.149, M462A.157, M462.165 and on.
- SOLO is solo in place: MASTER and SUB carry only the soloed strips. The AUX sends do not change.

## Controls

M470F (FADER page):

| Control | What it does |
|---|---|
| Input selector | The MXL flow of the channel. The outputs of the bucket are not in the list. A source that is gone shows its last name and GONE; its id is in the tooltip. |
| CH ON | Turns the channel on and off (also the PRE sends). |
| SOLO | Solo in place. |
| PAN · PUSH · PICK | Left … right, closer … away, and the height. On a placed channel they move its position on the map. Double-click: centre. |
| Fader | 0 dB at the top, off (∞) at the bottom, with the P&G taper. Double-click: 0 dB. |
| Meter | The bars of the AMS-81 (micro POD-22), or one vertical VU in the Ward-Beck.ca and McCurdy.ca themes |
| ROUTE · EQ | ROUTE turns this channel to the other page (M470R). EQ turns it to its equalizer. Only this channel turns. |
| GCA · GCAS | GCA puts the channel on GCA 1, then 2 … 8, then none. GCAS opens the GCA bucket. |
| Name tape | Click it to type a name. A new source puts a new tape on top. Click the strip of an old tape to go back to its source. |

M470R (ROUTE page):

| Control | What it does |
|---|---|
| M1 · M2 | The assigns to MASTER 1 (left) and MASTER 2 (right) |
| SUB 1 … 8 | The assigns to the SUB buses, in pairs: odd = the left share, even = the right share |
| SENS | The input trim, −20 … +20 dB |
| INSERT | The INSERT point. The INPUTS router patches its return (INS CH n). The bottom screw shows the INSERT RETURN. |
| TRANSDUCER | Opens the microphone of the channel (as a hold on the model number M470R) |
| AUX 1 … 4 | ON, PRE / PST and the send level (−60 = off … +10 dB) |

M473 and M479 (SUMMING): INSERT, ON, the input selector, M1 · M2, AUX 1 … 4, the fader, the meter and the name tape;
the M479 has ON and LEVEL for each AUX master. CHANNELS (M470B, from Channels.WBSps.ca) banks the console.

M470G (GCA):

| Control | What it does |
|---|---|
| ON | Off mutes each channel on this GCA. |
| Numbers | The channels on this GCA. Push a number to take that channel off. NO CHANNELS: none yet. |
| Fader | A gain on the fader of each channel on it, with the same scale as the M470F. The sends after the fader follow. The sends before the fader do not. |
| Name tape | Click it to type a name. |

Without the Tap, the buckets are dim and the controls do nothing.

## API

```
GET  /api/faders   {channels: [...] ×128, groups: [...] ×8, aux_masters: [...] ×4, gcas: [...] ×8, buses: {master, sub, aux}, outs: [...], error}
POST /api/faders   {"ch": 1…128, "flow"?, "sens_db"?, "filt"?, "comp"?, "ins"?, "level_db"?, "pan"?, "push"?, "pull"?, "on"?, "solo"?, "m1"?, "m2"?, "subs"?, "gca"?: 0…8}
POST /api/faders   {"ch": 1…128, "aux": 1…4, "level_db"?, "pre"?, "on"?}
POST /api/faders   {"group": 1…8, "flow"?, "filt"?, "comp"?, "ins"?, "level_db"?, "on"?, "m1"?, "m2"?}
POST /api/faders   {"group": 1…8, "aux": 1…4, "level_db"?, "pre"?, "on"?}
POST /api/faders   {"aux_master": 1…4, "level_db"?, "on"?}
POST /api/faders   {"gca": 1…8, "level_db"?, "on"?}
```

| Field | Values |
|---|---|
| `level_db` | Fader, group and GCA level as gain, −80 (off) … +15 dB; 0 = unity, the −15 mark of the scale (0 at the top); AUX send and AUX master −60 (off) … +10 dB |
| `sens_db` | −20 … +20 dB |
| `pan`, `push`, `pull` | −1 … +1 |
| `filt`, `comp`, `ins` | The EQ, COMPRESSOR and INSERT switches |
| `subs` | `[bool ×8]`, or `{"n": bool}` for SUB n only |
| `outs` | The summing outputs now: `{flow, label, bus: "sub"|"aux", n}` |

The Tap transmits `wbs-faders-master` (2 ch), `wbs-faders-sub` (8 ch) and `wbs-faders-aux` (4 ch). It also makes
`wbs-faders-s<n>` and `wbs-faders-a<n>` (1 ch) while a strip is routed to SUB n or AUX n. The insert sends are
`wbs-faders-filt-<n>`, `-comp-<n>`, `-ins-<n>`, `-gfilt-<n>`, `-gcomp-<n>` and `-gins-<n>`. The INTERCOM talks into
AUX n through `wbs-coms-aux<n>`.

The Tap keeps the settings in `faders.json` beside its log. Each setting is also a parameter of the Tap's registry
(`rust/src/plugin.rs` `params()`, `GET /api/params?module=faders`): `faders/3/level`, `faders/3/aux/2/on`,
`faders/group/1/level`, `faders/aux/4/on` and others. Each is an NMOS IS-07 tally and an IS-12 object with the same
path, and the API card of the XTM names it.

## Reuse it

The laws of the mix are plain functions with no audio card and no network: the fader, SENS, PAN, the AUX level, the fold
of any width to stereo, and the sum onto the buses (`rust/src/mix.rs`). `Strip`, `Group`, `AuxMaster` and `Gca` hold the
settings of one module each. `Strip::coefs` gives the gain of a channel onto each bus. Use these for your own mixer.
`plug()` is for the Audio Tap: it adds the whole console with its API.

## Files

| File | Job |
|---|---|
| `rust/src/lib.rs` | The state of the rack (strips, sub-groups, AUX masters), `GET`/`POST /api/faders`, the devices list and the start |
| `rust/src/names.rs` | The names of the insert modules and of the send and return flows |
| `rust/src/mix.rs` | The gain laws, the pan law, the fold to stereo and the sum onto the buses |
| `rust/src/inserts.rs` | The wiring of the inserts to the FILTERS and COMPRESSOR racks (over `/api/racks`) and to the ROUTER |
| `rust/src/worker.rs` | The worker thread: it reads the inputs and the returns, mixes, and writes the buses |
| `rust/src/store.rs` | The settings in `faders.json`, with the loads of older files |
| `rust/src/plugin.rs` | The plugin for the Tap host: the route, the signal path and the parameters |
| `rust/build.rs` | Writes the endpoint catalogue of the plugin |
| `web/index.ts` | The FADERS and FADER ROUTE racks: the draw, the clicks, the drags and the paint |
| `web/M470F.ts` | The M470F / M470R module and its two pages |
| `web/strip-keys.ts` | The keys (lamp and wink) and the text helpers of the modules |
| `web/placed.ts` | The values that a placed channel takes from the placement |
| `web/insert-return.ts` | The INSERT key and the INSERT RETURN screw |
| `web/lost-source.ts` | What a selector shows when its flow is gone: the last name and GONE, the id in the tooltip |
| `web/tape-stack.ts` | The name tapes and their stack |
| `web/summing.ts` | The SUMMING rack: the M473 sub-groups and the M479 |
| `web/gca.ts` | The GCA bucket: the eight M470G |
| `module.json` | The cards of the modules: their names, their guides and where their code is |
| `rust/examples/use_it.rs` | The shortest use of the crate |
| `web/console-inserts.ts` | The CONSOLE EQ and SUMMING FX racks |
| `web/strip-meter.ts` | The meter of a strip, by theme |
| `web/mic-panel.ts` | The microphone of the M470R: the catalogue, the mic of each channel, the MIC and SET boards |
| `web/faders.ts` | The state of the face: the poll of `GET /api/faders`, the INSERT returns of the router, and the `POST`s |
| `web/faders.css` | The styles of the face |
| `test/module-test.json` | The checks for `tools/module-test.mjs` (see [TEST.md](TEST.md)) |
| `test/golden/` | The snapshots of the face for `tools/module-test.mjs --golden` (one file per view) |
| `rust/tests/golden.rs` | The golden-file test of the sound (see [TEST.md](TEST.md)) |
| `rust/tests/golden/` | The stored responses of `golden.rs` (one file per case) |

The XTM mounts `web/` as `Faders.WBSps.ca/`, and the Tap mounts the repo as `modules/Faders.WBSps.ca/`. The face
imports other modules only through the XTM shell: `src/modules/elma-knob.ts` (WebRouter),
`src/modules/insert-faces.ts` (Filters, Compressor), `src/modules/channels-bank.ts` (Channels), `src/meters/pod22.ts`
(POD22) and `src/modules/mic-drawings.ts` (Microphones.Like.audio).

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer.
Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
