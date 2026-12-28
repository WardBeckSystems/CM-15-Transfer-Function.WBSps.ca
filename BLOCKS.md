# Block diagrams: Transfer-Function.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## CM-15 Transfer Function Analyser

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INPUT | input | Planar audio of the flow, processed in place | – |
| CHAIN ON | switch | Insert off in the chain: the whole insert is bypassed, pre and post stage included | `racks/cm-15/on` |
| PRE GAIN | gain | Host pre stage (Ward-Beck-Plugin-Core): -20 to +40 dB | `racks/cm-15/pre_gain_db` |
| DRIVE IN | dynamics | Soft clip tanh(k x) / tanh(k), k = drive % / 10; none at 0 % | `racks/cm-15/pre_drive` |
| MEASUREMENT | processor | The flow received, channel CH (1 to 64); the audio passes unchanged | `racks/cm-15/ch` |
| REFERENCE KEY | input | KEY flow, same channel CH. No KEY: the measurement against itself | – |
| RUN | switch | Out: the readings freeze | `racks/cm-15/insert` |
| DELAY FINDER | detector | AUTO: phase transform cross-correlation of 32768 samples; peak from -1024 to +16384 samples, between samples by parabola | `racks/cm-15/auto` |
| REFERENCE DELAY | delay | Delays the reference by the whole samples found (0 or more); a new delay restarts the averages | – |
| FFT FRAMES | processor | 16384 point Hann frames, half overlapped | – |
| SPECTRA AVERAGE | detector | Sxx, Syy, Sxy averaged over AVG (0.5 to 30 s) | `racks/cm-15/avg_s` |
| RESET | control | Starts the finder and the averages again | `racks/cm-15/reset` |
| H AND COHERENCE | processor | H = Sxy / Sxx and coherence at 120 points 1/12 octave apart (19.8 Hz to 19 kHz) | – |
| IMPULSE RESPONSE | processor | Inverse FFT of H: 16 samples before the delay to 112 after | – |
| CURVES | meter | VIEW: magnitude, phase and coherence, or impulse response; delay in ms | `racks/cm-15/view` |
| DRIVE OUT | dynamics | The same soft clip after the module | `racks/cm-15/out_drive` |
| OUTPUT TRIM | gain | Host post stage: -20 to +20 dB | `racks/cm-15/out_db` |
| OUTPUT | output | The flow after the insert | – |
