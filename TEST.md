# Test: FADERS

Ten M470F faders with their M470R routes, and the eight M473 sub-groups (SUMMING).

## Automated

From the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Faders.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists:

- links: every link in this repo's Markdown and HTML resolves, files tracked by git, `#anchors` on their headings
- rust: `cargo test` of `wbs-faders` in the Audio Tap's checkout
- browser: the XTM built and opened headless, CONSOLE → FADERS pressed: at least 9 modules (a bank: 8 channels + M470B); M470F and M470B shown; no part spilling out of a module, no script error
- browser: the XTM built and opened headless, CONSOLE → FADER ROUTE pressed: at least 9 modules (a bank: 8 channels + M470B); M470R and M470B shown; no part spilling out of a module, no script error
- browser: the XTM built and opened headless, CONSOLE → SUMMING pressed: at least 9 modules; M473, M479 shown; no part spilling out of a module, no script error
- api (when the Tap answers on :8467, GET only): `/api/faders` answers 200 JSON with the listed keys

Exit 0: every part passed or was skipped. A failure says why under the summary table; the screenshot is in the scratch folder.

## By hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM.

1. Open CONSOLE → FADERS. Pick a source on a fader's red selector: its meter bar moves.
2. Move the fader, turn PAN, press CH ON: the masters follow. Channels 9 … 12 are stereo.
3. Open CONSOLE → FADER ROUTE: MASTER 1 · 2, SUB 1 … 6, AUX 1 … 4 with PRE (lit: before the fader).
4. Hold an M470R model number: the MIC panel (MAKER, MODEL, TYPE, PATTERN). Hold again: back.
5. Open CONSOLE → SUMMING. Pick a bus on an M473; M1 / M2, the AUX sends and its fader route it to the masters and auxes.

## Links

[.github/workflows/links.yml](.github/workflows/links.yml) checks every Markdown link on each push, pull request and weekly
(two at a time; a 429 counts as fine). Outside links from here: add `--external` to the command above.
