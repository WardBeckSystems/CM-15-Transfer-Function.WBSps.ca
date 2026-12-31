# CM-15 Transfer Function Analyser

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### CM-15 Transfer Function Analyser

```mermaid
flowchart LR
    CM_15__input(["INPUT"])
    CM_15__chain_on{{"CHAIN ON"}}
    CM_15__pre_gain[/"PRE GAIN"\]
    CM_15__drive_in["DRIVE IN"]
    CM_15__measurement["MEASUREMENT"]
    CM_15__key(["REFERENCE KEY"])
    CM_15__run{{"RUN"}}
    CM_15__finder>"DELAY FINDER"]
    CM_15__delay["REFERENCE DELAY"]
    CM_15__frames["FFT FRAMES"]
    CM_15__averages>"SPECTRA AVERAGE"]
    CM_15__reset[["RESET"]]
    CM_15__transfer["H AND COHERENCE"]
    CM_15__impulse["IMPULSE RESPONSE"]
    CM_15__display>"CURVES"]
    CM_15__drive_out["DRIVE OUT"]
    CM_15__trim_out[/"OUTPUT TRIM"\]
    CM_15__output(["OUTPUT"])
    CM_15__input --> CM_15__chain_on
    CM_15__chain_on --> CM_15__pre_gain
    CM_15__pre_gain --> CM_15__drive_in
    CM_15__frames --> CM_15__averages
    CM_15__averages --> CM_15__transfer
    CM_15__transfer --> CM_15__display
    CM_15__averages --> CM_15__impulse
    CM_15__impulse --> CM_15__display
    CM_15__key --> CM_15__delay
    CM_15__key --> CM_15__finder
    CM_15__finder -.-> CM_15__delay
    CM_15__finder -.-> CM_15__display
    CM_15__reset -.-> CM_15__finder
    CM_15__reset -.-> CM_15__averages
    CM_15__drive_out --> CM_15__trim_out
    CM_15__trim_out --> CM_15__output
    CM_15__chain_on --> CM_15__output
    CM_15__drive_in --> CM_15__measurement
    CM_15__measurement --> CM_15__drive_out
    CM_15__measurement --> CM_15__run
    CM_15__run --> CM_15__frames
    CM_15__run --> CM_15__finder
    CM_15__delay --> CM_15__frames
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **CM-15 Transfer Function Analyser** | DELAY, LEVEL AND PHASE OF A PATH | [#scanalyzers-3](https://xtm.wbsps.ca/#scanalyzers-3) | new module | [wbs-transfer-function](https://github.com/WardBeckSystems/CM-15-Transfer-Function.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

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

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### CM-15 Transfer Function Analyser

#### What it is for

The CM-15 compares what goes into a path with what comes out of it. Use it to find the delay of a loudspeaker or a line, and to see how the path changes the sound.

#### How it works

The Audio Tap runs the CM-15 on two flows. KEY is the reference: what goes in. RECEIVER is the measurement: what comes out. The module first finds the delay between them. Then it shows the change of level and of phase for each frequency. It works with the programme itself, so you need no test tone. The sound of RECEIVER goes through without a change.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the output of the path, such as a microphone in front of the loudspeaker. |
| 2 | **KEY** | In the drawer under the bottom screw. Selects the input of the path, such as the mix that feeds the loudspeaker. |
| 3 | **Delay screen** | Shows the delay in ms and how far sound goes in that time, in metres. It shows FINDING while it looks for the delay. |
| 4 | **COH screen** | Shows the mean coherence from 100 Hz to 10 kHz. 1 means that all of the output comes from the input. |
| 5 | **Curves** | With TF: the level in white (±18 dB), the coherence dashed, and the phase in red below (±180°). With IR: the response over time. |
| 6 | **TF and IR** | Select what the screen shows: TF is the transfer function, IR is the impulse response. It starts at TF. |
| 7 | **AUTO** | Lit: the module looks for the delay all the time. Out: it keeps the delay that it found. It starts lit. |
| 8 | **AVG** | Sets the time of the average, from 0.5 to 30 s. It starts at 3 s. |
| 9 | **CH** | Selects the channel of both flows, 1 to 64. It starts at 1. |
| 10 | **RESET** | Starts the averages and the search for the delay again. |
| 11 | **RUN lamp** | Lights while the module measures. |
| 12 | **RUN** | Lit: the module measures. Out: the readings stay as they are. |

#### How to find the delay for a second loudspeaker

1. Push the bottom screw to open the drawer.
2. Pick the mix that feeds the loudspeakers at KEY.
3. Pick the measurement microphone at RECEIVER, then push the screw again.
4. Turn the second loudspeaker off, play the programme and read the Delay screen.
5. Turn the first loudspeaker off and the second one on, push RESET and read again.
6. Subtract the smaller delay from the larger one.

**Result:** The difference is the delay to set for the nearer loudspeaker.

#### How to see how a path changes the sound

1. Pick the input of the path at KEY and its output at RECEIVER.
2. Push TF.
3. Turn AVG up until the Curves are steady.
4. Read the white curve where the coherence is high.

**Result:** A flat white line at 0 dB is a path that does not change the level.

#### How to keep a delay that is correct

1. Wait until the Delay screen shows a steady value.
2. Push AUTO so that its lamp goes out.

**Result:** The module keeps this delay, also when the programme stops.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The Delay screen stays at FINDING. | The two flows do not have the same sound, or one is silent. | Check KEY and RECEIVER, and play the programme. |
| COH is low. | The microphone also hears noise, the room or other loudspeakers. | Move the microphone nearer to the loudspeaker and turn AVG up. |
| The delay is negative. | KEY and RECEIVER are the wrong way round, or the measurement is ahead. | Change the two flows. |
| The Curves do not move. | RUN is out. | Push RUN until it lights. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the CM-15 Transfer Function Analyser" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: SCANALYZERS in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number CM-15 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#scanalyzers-3](https://xtm.wbsps.ca/#scanalyzers-3). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the path's output at RECEIVER.
3. PICK the path's input at KEY, below it.
4. PUSH the screw again to close it.
5. TURN AVG up for steady curves.
6. PUSH TF or IR to pick the view.
7. WATCH the delay. The curve shows the path.
<!-- /made:use -->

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

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| CM-15 | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| CM-15 | key | any MXL flow (KEY); none: its own input | 1 … 64 | the rate of the flow |
| CM-15 | out | `wbs-rack-cm-15`, named `<source>.Analyzed` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/cm-15/avg_s` is `GetRacksCm15AvgS` and `SetRacksCm15AvgS`; by OSC, the address `/racks/cm-15/avg_s`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `CM-15.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "CM-15",
  "module": "CM-15",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": true,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "avg_s": 3,
    "auto": true,
    "ch": 1,
    "view": 0,
    "reset": false,
    "pre_gain_db": 0,
    "pre_drive": 0,
    "…": "2 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"CM-15","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"CM-15","settings":{"avg_s":3}}'
curl -s localhost:8467/api/racks -d '{"id":"CM-15","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/cm-15/on` | CM-15 · IN | bool | true, false | – | – | get, set |
| `racks/cm-15/insert` | CM-15 · INSERT | bool | true, false | – | – | get, set |
| `racks/cm-15/avg_s` | CM-15 · AVG | number | 0.5 … 30 | s | 0.5 | get, set |
| `racks/cm-15/auto` | CM-15 · AUTO | bool | true, false | – | – | get, set |
| `racks/cm-15/ch` | CM-15 · CH | number | 1 … 64 | – | 1 | get, set |
| `racks/cm-15/view` | CM-15 · VIEW (0 TF, 1 IR) | number | 0 … 1 | – | 1 | get, set |
| `racks/cm-15/reset` | CM-15 · RESET | action | – | – | – | fire |
| `racks/cm-15/pre_gain_db` | CM-15 · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/cm-15/pre_drive` | CM-15 · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/cm-15/out_drive` | CM-15 · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/cm-15/out_db` | CM-15 · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-transfer-function`](https://github.com/WardBeckSystems/CM-15-Transfer-Function.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const FRAME: usize = 16384` | The frame of the transfer function and its hop. |
| `const POINTS: usize = 120` | The points of the curves: 120, 1/12 octave apart. |
| `const POINT_1_KILOHERTZ: usize = 68` | The point of the curves at 1 kilohertz. |
| `const IMPULSE_RESPONSE_BEFORE: usize = 16` | The samples of the impulse response shown before the delay. |
| `const IMPULSE_RESPONSE_LENGTH: usize = 128` | The samples of the impulse response shown, in all. |
| `const AVERAGE_SECONDS_RANGE: (f32, f32) = (0.5, 30.0)` | The range of `AVG`, the averaging time in seconds. |
| `const CHANNEL_RANGE: (f32, f32) = (1.0, 64.0)` | The range of `CH`, the channel of both flows. |
| `fn points() -> Vec<f64>` | Gives the frequencies of the points (hertz). |
| `struct CM15` | The CM-15 Transfer Function Analyser: RUN, `AVG`, AUTO, `CH`, VIEW (transfer function / impulse response), RESET. |
| `fn new() -> CM15` (`CM15`) | Running, `AVG` 3 seconds, AUTO on, channel 1, the transfer function shown. |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`CM15`) | Analyses without a KEY: the measurement against itself (H = 1, no delay). |
| `fn process_keyed(&mut self, sample_rate: u32, channels: &mut [&mut [f32]], key: &[&[f32]])` (`CM15`) | Analyses the MEASUREMENT (`channels`, the flow received) against the REFERENCE (`key`, the KEY flow); the audio is not changed. |
| `fn keyed(&self) -> bool` (`CM15`) | The KEY is the REFERENCE. |
| `fn delay_samples(&self) -> Option<f64>` (`CM15`) | The delay found, in samples (with its fraction; negative: the measurement is ahead). |
| `fn at(&self, point_index: usize) -> (Option<f64>, Option<f64>, Option<f64>)` (`CM15`) | The magnitude (decibels), phase (degrees) and coherence at point `point_index`. |
| `fn impulse(&self) -> &[f64]` (`CM15`) | The impulse response shown (`IMPULSE_RESPONSE_BEFORE` samples before the delay). |
| `fn coherence(&self) -> Option<f64>` (`CM15`) | The mean coherence, 100 hertz … 10 kilohertz. |
| `fn settings(&self) -> Value` (`CM15`) | The controls as JSON (JavaScript Object Notation). |
| `fn set(&mut self, controls: &Map<String, Value>) -> Result<(), String>` (`CM15`) | Changes the controls named in `controls`, each checked; nothing changes when one is wrong. |
| `fn meters(&self) -> Value` (`CM15`) | The meters: RUN lamp, the delay (milliseconds and samples, null until found), the mean coherence, and the curves at the 120 points (magnitude in decibels to … |

Insert id: `CM-15`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `found`, `delay_ms`, `delay_samples`, `coh_mean`, `frames`, `mag`, `phase`, `coh`, `ir`.

### Face

| Export | File | What it is |
|---|---|---|
| `cm15(id, rackBreak)` | [web/CM-15.ts](web/CM-15.ts) | Makes a CM-15 face with id `id`. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `view`, `auto`, `avg_s`, `ch`, `reset`, `insert`.

`data-*` handles (the code looks for them): `data-c`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-cols`, `data-ir-screen`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-transfer-function = { git = "https://github.com/WardBeckSystems/CM-15-Transfer-Function.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! Measures a path that delays by 10 milliseconds, with the CM-15. Run: cargo run --example use_it
use wbs_transfer_function::{CM15, POINT_1_KILOHERTZ};

fn main() {
    let mut noise_state = 1u32; // white noise as the source
    let source: Vec<f32> = (0..240_000).map(|_| { noise_state ^= noise_state << 13; noise_state ^= noise_state >> 17; noise_state ^= noise_state << 5; (noise_state as f32 / u32::MAX as f32 - 0.5) * 0.2 }).collect();
    let mut path = [vec![0.0; 480], source[..source.len() - 480].to_vec()].concat(); // 480 samples late
    let mut analyser = CM15::new();
    for (out, into) in path.chunks_mut(256).zip(source.chunks(256)) {
        analyser.process_keyed(48_000, &mut [out], &[into]); // MEASUREMENT, then the KEY: the REFERENCE
    }
    let (decibels, _phase, coherence) = analyser.at(POINT_1_KILOHERTZ);
    println!("delay {:.1} samples, 1 kHz {:.1} dB, coherence {:.2}", analyser.delay_samples().unwrap(), decibels.unwrap(), coherence.unwrap());
    assert!((analyser.delay_samples().unwrap() - 480.0).abs() < 0.5);
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-transfer-function` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `CM-15` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `Transfer-Function.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/scanalyzers-view.ts`):

  ```ts
  import { cm15 } from '../../Transfer-Function.WBSps.ca/web/CM-15';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Transfer-Function.WBSps.ca
```
<!-- /made:test -->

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

## MIDI 2.0

The files [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json) give the MIDI (Musical Instrument Digital Interface) 2.0 profile. The status is draft. The manufacturer identifier 7D is for development only. A tool writes these files. Do not edit them.

The Audio Tap makes no MIDI 2.0 device for an insert, and the CM-15 is an insert. The profile files list the parameters of
all inserts, not only of the CM-15. To control the CM-15, use `POST /api/racks`.

## Install and deploy

The face is part of the XTM. The DSP (Digital Signal Processing) crate `wbs-transfer-function` is part of the Audio Tap.

1. [Install the Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap#-quick-start). The release contains the insert.
2. Open the XTM.

To use a change of the source, do these steps:

1. The Audio Tap gets `wbs-transfer-function` through `wbs-inserts` of Ward-Beck-Plugin-Core. In a WBSps.ca checkout,
   `.cargo/config.toml` makes Cargo use the local clone. In other places, run `cargo update -p wbs-transfer-function` in the
   Audio Tap.
2. In the Audio Tap, run `linux/run.sh` to build and start it. Run `linux/install.sh` to install it as a service.
3. Put the commit of this repository in the `Transfer-Function.WBSps.ca` submodule of the XTM. Then build the XTM:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm ci
npm run dev      # a development page on this computer
npm run build    # the site, in dist/
```

To publish the site, the maintainer runs `./deploy.sh` in the XTM. It needs the server credentials.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
