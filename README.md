# CM-15 Transfer Function Analyser

A dual-channel FFT analyser for the Ward-Beck XTM and the Ward-Beck Audio Tap: what a path does to a signal, measured
from the signal itself. **REFERENCE** (the KEY flow: what goes in) against **MEASUREMENT** (the flow its RECEIVER
picks: what comes out). On a broadcast job it aligns delay towers and subs, checks a path end to end, times a remote:
the **delay**, the **magnitude**, the **phase**, the **coherence** and the **impulse response**. CM = Code Module,
software only.

To use it, pick the output of the path at RECEIVER and its input at KEY, then play sound through the path. The screen
shows the delay in ms and in metres of air. To use it in a program of your own, take the crate `wbs-transfer-function`: it
needs no host and no Tap ([the example](rust/examples/use_it.rs)).

From the DSP Modules Audit of 2026-12-13 (2026|59), item 2.14
([XTM.WBSps.ca#137](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/137)); it stands in the XTM's SCANALYZERS
view, bucket 3 (ANALYZERS ▸ SCANALYZERS), beside two CM-14 Real-time Analysers.

## Controls

| Control | Range         | What it does |
|---------|---------------|--------------|
| RECEIVER | any flow of the Tap | the MEASUREMENT: what comes out of the path; the bottom screw opens it |
| KEY     | any flow of the Tap | the REFERENCE: what goes into the path, beside RECEIVER |
| RUN     | on / off      | off: the readings freeze |
| TF / IR | one of two    | the glass shows the transfer function (magnitude ±18 dB, coherence 0 … 1 dashed, phase ±180° red) or the impulse response |
| AUTO    | on / off      | the delay finder runs; off: the delay found is held |
| AVG     | 0.5 … 30 s    | the averaging (the plain mean until AVG is reached) |
| CH      | 1 … 64        | the channel of both flows |
| RESET   | push          | the averages and the finder start again |

Meters: `delay_ms`, `delay_samples` (null until found; negative: the measurement is ahead), `coh_mean`
(100 Hz … 10 kHz), `mag` / `phase` / `coh` at 120 points 1/12 octave apart (point 68 = 1 kHz), `ir` (128 samples,
from 16 before the delay), `frames`. About 2.5 kB a poll.

## How it works

1. **The delay finder**: every 32768 samples (0.68 s at 48 kHz) the cross spectrum of the last 32768 of each,
   averaged over the runs and phase-transformed (GCC-PHAT: every frequency counts alike, so the peak is one sample
   wide whatever the source's colour or the path's EQ); its peak, between samples by a parabola, is the delay
   (−21 … +341 ms at 48 kHz). The reference is delayed by its whole samples; a new delay starts the averages again.
2. **The transfer function**: frames of 16384 (Hann, half overlapped, 2.9 Hz bins), Sxx, Syy and Sxy averaged; at each
   point the sums over its bins give H = Sxy / Sxx (the fraction of a sample left of the delay taken out of the phase)
   and the coherence |Sxy|² / (Sxx Syy).
3. **The impulse response**: the inverse FFT of H.

Any programme works as the source where it has energy; pink noise or a sweep from the Generators covers every band.

## Layout

- `rust/`: the DSP, crate `wbs-transfer-function` (its own workspace, rustfft). Ward-Beck-Plugin-Core's inserts take
  it by git URL as the keyed insert `CM-15`; the Audio Tap runs it in its buckets (`/api/racks`, id `CM-15`); the audio
  passes through (`<source>.Analyzed`).
- `web/CM-15.ts`, `web/tf.css`: the face, for the XTM's SCANALYZERS view (`src/views/scanalyzers-view.ts` in the XTM).
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
