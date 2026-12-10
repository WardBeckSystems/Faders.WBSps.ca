# Faders.WBSps.ca

The **FADERS** rack of the Ward-Beck XTM (the footer's MIX drop-up): ten M470F faders, the Penny & Giles fader of
the AMS-81 with the M470A's four AUX sends and the M470C's assigns (MASTER 1 / 2, SUB 1 … 8), onto the console's
buses. Channels 1 … 8 are mono (an MXL flow's first channel), 9 … 12 stereo. Hold a model number for the M470R
microphone panel.

## Layout

The face and the engine go together, one repo:

| | |
|---|---|
| `web/` | the XTM face, mounted in [XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca) as `Faders.WBSps.ca/` |
| `rust/` | the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) plugin (crate `wbs-faders`, `/api/faders`), mounted in the Tap as `modules/Faders.WBSps.ca/` and built in its workspace (it plugs into the Tap's `plugin/` contract) |

Test procedure and link check: [TEST.md](TEST.md).

Copyright (c) 2026 Ward-Beck Systems (Ward-Beck.com - Ward-Beck.ca). All rights reserved.
Copyright (c) 2016 Tony Kuzub. All rights reserved.
