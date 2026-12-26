# Test: CM-15 Transfer Function Analyser

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP (`rust/`, its own workspace; in the Audio Tap it is `modules/Transfer-Function.WBSps.ca`): `cargo test` in
`rust/`, or `cargo test -p wbs-transfer-function` from a workspace that patches it in. Known answers, pink noise at
48 kHz in 256-frame blocks:

- **ten_milliseconds_and_6_decibel_bell_read_10_milliseconds_and_6_decibels** (the done-when of XTM.WBSps.ca#137, on a known path): 10 s of pink
  noise through a 480-sample delay and a +6 dB bell at 1 kHz (Q 1) reads **10.00 ms** (480.02 samples), **+5.99 dB**
  and 0.0° at 1 kHz, coherence **0.9994** there (mean 0.9999 over 100 Hz … 10 kHz); 250 Hz within 0.3 dB of the bell.
- **itself_is_unity**: no KEY: 0 dB, 0°, coherence 1, delay 0 at every point from 30 Hz.
- **gain_polarity_and_long_delays**: −6 dB with the polarity turned reads −6.02 dB and 180°; 1234 and 5000 samples are
  found within 0.05 sample.
- **delay_between_samples**: 480.5 samples reads 480.5 ± 0.1, the phase flat.
- **impulse_response_of_delay**, **coherence_falls_with_another_source** (another source as loud: about 0.5; noise
  alone: under 0.2, no delay), **run_reset_and_settings**.

With the modules themselves: `cargo test -p wbs-inserts --test transfer` in Ward-Beck-Plugin-Core runs pink noise
through the M423K at 10 ms and the M462 with its MID at 1 kHz, +6 dB, into the CM-15 insert (KEY = the pink noise),
and checks the same numbers. The golden file: `tests/golden/CM-15.json`.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Transfer-Function.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on ANALYZERS ▸
SCANALYZERS (the CM-15 in bucket 3), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM, ANALYZERS ▸ SCANALYZERS, bucket 3.

1. Play pink noise from the Generators into a path (a M423K and an EQ in the buckets, or out to a loudspeaker and back
   through a microphone).
2. On the CM-15: RECEIVER = the path's output, KEY = the pink noise.
3. The delay screen shows FINDING, then the delay in ms and metres; the coherence screen climbs towards 1.
4. TF: the EQ's curve in white, its phase in red dots, the coherence dashed. IR: one spike for a delay, a ring for an EQ.
5. Move the M423K: the delay follows within a second; the averages start again.
6. RUN off: frozen. RESET: from the start.

Last test by hand: not recorded yet.
