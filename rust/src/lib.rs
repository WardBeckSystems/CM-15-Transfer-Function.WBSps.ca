// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! CM-15, the Transfer Function Analyser: what a path does to a signal, from the signal itself. REFERENCE (the KEY
//! flow: what goes in) against MEASUREMENT (the flow it receives: what comes out). On a broadcast job it aligns delay
//! towers and subs, checks a path end to end, times a remote: the delay, the magnitude, the phase, the coherence and
//! the impulse response.
//!
//! DSP Modules Audit 2026-12-13 (2026|59), item 2.14, XTM.WBSps.ca#137 (user, 2026-12-04: "CM code Module should be
//! the model number"; 2026-12-13: "each deserves its own repo"). This repo's DSP, wrapped as a keyed insert by
//! Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks; the face stands in the XTM's
//! SCANALYZERS view, rack 3 (ANALYZERS ▸ SCANALYZERS). The audio passes through untouched. Any programme works as the
//! source; pink noise or a sweep from the Generators is quickest. Not a 1 ms job: frames of 16384.
//!
//! The signal (channel CH of each flow):
//!
//! 1. The delay finder (AUTO): every 0.68 s (32768 samples) the cross spectrum of the last 32768 samples of each,
//!    averaged over the runs, phase-transformed (GCC-PHAT: every frequency counts alike, so the peak is one sample
//!    wide whatever the source's colour or the path's EQ); its peak, between samples by a parabola, is the delay
//!    (−21 … +341 ms at 48 kHz). The reference is delayed by its whole samples before the next step; a new delay
//!    starts the averages again.
//! 2. Frames of 16384 (Hann, half overlapped, 2.9 Hz bins at 48 kHz): Sxx, Syy, Sxy averaged (AVG 0.5 … 30 s, the
//!    plain mean until AVG is reached).
//! 3. At 120 points, 1/12 octave apart (19.8 Hz … 19 kHz, one on 1 kHz): the sums over the point's bins give
//!    H = Sxy / Sxx (magnitude dB, phase °, the fraction of a sample left of the delay taken out of the phase) and the
//!    coherence |Sxy|² / (Sxx Syy) (1: all of the output comes from the input; noise, reverb or another source lower it).
//! 4. The impulse response: the inverse FFT of H, 16 samples before the delay to 112 after.
//!
//! RUN off: the readings freeze. RESET: start the averages and the finder again.

use rustfft::num_complex::Complex64;
use rustfft::{Fft, FftPlanner};
use serde_json::{json, Map, Value};
use std::f64::consts::PI;
use std::sync::Arc;

/// The frame of the transfer function and its hop. Why: 2.9 Hz bins resolve a sub's response at 48 kHz.
pub const FRAME: usize = 16384;
const HOP: usize = FRAME / 2;
/// The delay finder's window, and the rings that hold both signals. Why: 32768 samples find delays up to 341 ms
/// (a delay tower 117 m away) with half the window still overlapping.
const FIND: usize = 32768;
const RING: usize = 65536;
/// The negative delays the finder looks at (the measurement ahead of the reference), samples.
const MAX_AHEAD: usize = 1024;
/// The points of the curves: 120, 1/12 octave apart.
pub const POINTS: usize = 120;
/// The point of the curves at 1 kHz.
pub const POINT_1K: usize = 68;
/// The samples of the impulse response shown before the delay.
pub const IR_BEFORE: usize = 16;
/// The samples of the impulse response shown, in all.
pub const IR_LEN: usize = 128;
/// The range of AVG, s. Why: `set` checks it, and the face draws it.
pub const AVG_S: (f32, f32) = (0.5, 30.0);
/// The range of CH, the channel of both flows.
pub const CH: (f32, f32) = (1.0, 64.0);

/// Gives the frequencies of the points (Hz). Why: the face draws its axis from the same law.
pub fn points() -> Vec<f64> {
    (0..POINTS).map(|i| 1000.0 * 2f64.powf((i as f64 - POINT_1K as f64) / 12.0)).collect()
}

/// The FFTs and the window. Why: planned once.
struct Plan {
    fwd: Arc<dyn Fft<f64>>,
    inv: Arc<dyn Fft<f64>>,
    ffwd: Arc<dyn Fft<f64>>,
    finv: Arc<dyn Fft<f64>>,
    win: Vec<f64>,
    scratch: Vec<Complex64>,
}

impl Plan {
    fn new() -> Plan {
        let mut p = FftPlanner::<f64>::new();
        let (fwd, inv, ffwd, finv) = (p.plan_fft_forward(FRAME), p.plan_fft_inverse(FRAME), p.plan_fft_forward(2 * FIND), p.plan_fft_inverse(2 * FIND));
        let len = [&fwd, &inv, &ffwd, &finv].iter().map(|f| f.get_inplace_scratch_len()).max().unwrap_or(0);
        let win = (0..FRAME).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / FRAME as f64).cos()).collect();
        Plan { fwd, inv, ffwd, finv, win, scratch: vec![Complex64::default(); len] }
    }
}

/// The CM-15 Transfer Function Analyser: RUN, AVG, AUTO, CH, VIEW (TF / IR), RESET. KEY = REFERENCE.
pub struct CM15 {
    run: bool,
    avg_s: f32,
    auto: bool,
    ch: usize,
    view: u8,
    rate: u32,
    plan: Option<Plan>,
    ref_ring: Vec<f64>,
    meas_ring: Vec<f64>,
    at: usize,
    filled: usize,
    since_hop: usize,
    since_find: usize,
    // the averages
    sxx: Vec<f64>,
    syy: Vec<f64>,
    sxy: Vec<Complex64>,
    frames: u64,
    gacc: Vec<Complex64>,
    finds: u64,
    // the delay: whole samples (the reference is delayed by this) and the rest
    delay: usize,
    frac: f64,
    signed: f64,
    found: bool,
    // the readings
    mag: Vec<Option<f64>>,
    phase: Vec<Option<f64>>,
    coh: Vec<Option<f64>>,
    ir: Vec<f64>,
    coh_mean: Option<f64>,
    a: Vec<Complex64>,
    b: Vec<Complex64>,
    fa: Vec<Complex64>,
    fb: Vec<Complex64>,
}

impl Default for CM15 {
    fn default() -> CM15 {
        CM15::new()
    }
}

impl CM15 {
    /// Running, AVG 3 s, AUTO on, channel 1, the transfer function shown.
    pub fn new() -> CM15 {
        CM15 {
            run: true,
            avg_s: 3.0,
            auto: true,
            ch: 1,
            view: 0,
            rate: 0,
            plan: None,
            ref_ring: Vec::new(),
            meas_ring: Vec::new(),
            at: 0,
            filled: 0,
            since_hop: 0,
            since_find: 0,
            sxx: Vec::new(),
            syy: Vec::new(),
            sxy: Vec::new(),
            frames: 0,
            gacc: Vec::new(),
            finds: 0,
            delay: 0,
            frac: 0.0,
            signed: 0.0,
            found: false,
            mag: vec![None; POINTS],
            phase: vec![None; POINTS],
            coh: vec![None; POINTS],
            ir: vec![0.0; IR_LEN],
            coh_mean: None,
            a: Vec::new(),
            b: Vec::new(),
            fa: Vec::new(),
            fb: Vec::new(),
        }
    }

    /// Makes the buffers at a new rate. Why: `process` must not allocate in the steady state.
    fn shape(&mut self, rate: u32) {
        if rate == self.rate && self.plan.is_some() {
            return;
        }
        self.rate = rate;
        self.plan = Some(Plan::new());
        self.ref_ring = vec![0.0; RING];
        self.meas_ring = vec![0.0; RING];
        self.a = vec![Complex64::default(); FRAME];
        self.b = vec![Complex64::default(); FRAME];
        self.fa = vec![Complex64::default(); 2 * FIND];
        self.fb = vec![Complex64::default(); 2 * FIND];
        self.sxx = vec![0.0; FRAME / 2 + 1];
        self.syy = vec![0.0; FRAME / 2 + 1];
        self.sxy = vec![Complex64::default(); FRAME / 2 + 1];
        self.gacc = vec![Complex64::default(); 2 * FIND];
        self.restart();
    }

    /// Starts everything again: the rings, the averages, the finder, the readings. Why: RESET, a new rate.
    fn restart(&mut self) {
        self.at = 0;
        self.filled = 0;
        self.since_hop = 0;
        self.since_find = 0;
        self.ref_ring.iter_mut().for_each(|x| *x = 0.0);
        self.meas_ring.iter_mut().for_each(|x| *x = 0.0);
        self.gacc.iter_mut().for_each(|x| *x = Complex64::default());
        self.finds = 0;
        self.delay = 0;
        self.frac = 0.0;
        self.signed = 0.0;
        self.found = false;
        self.clear_averages();
    }

    /// Starts the averages again. Why: a new delay makes the old frames wrong.
    fn clear_averages(&mut self) {
        self.sxx.iter_mut().for_each(|x| *x = 0.0);
        self.syy.iter_mut().for_each(|x| *x = 0.0);
        self.sxy.iter_mut().for_each(|x| *x = Complex64::default());
        self.frames = 0;
        self.mag.iter_mut().for_each(|x| *x = None);
        self.phase.iter_mut().for_each(|x| *x = None);
        self.coh.iter_mut().for_each(|x| *x = None);
        self.ir.iter_mut().for_each(|x| *x = 0.0);
        self.coh_mean = None;
    }

    /// Analyses without a KEY: the measurement against itself (H = 1, no delay). Why: the insert's plain call.
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if chans.is_empty() {
            return;
        }
        let c = (self.ch - 1).min(chans.len() - 1);
        // the same samples as reference and measurement
        let own: &[f32] = &chans[c][..];
        self.analyse(sample_rate, own, own);
    }

    /// Analyses the MEASUREMENT (`chans`, the flow received) against the REFERENCE (`key`, the KEY flow); the audio is
    /// not changed. No allocation in the steady state.
    pub fn process_keyed(&mut self, sample_rate: u32, chans: &mut [&mut [f32]], key: &[&[f32]]) {
        if chans.is_empty() {
            return;
        }
        let c = (self.ch - 1).min(chans.len() - 1);
        let meas: &[f32] = &chans[c][..];
        let r = if key.is_empty() { meas } else { key[(self.ch - 1).min(key.len() - 1)] };
        self.analyse(sample_rate, r, meas);
    }

    /// The KEY is the REFERENCE. Why: the Tap's racks give a keyed module its KEY flow.
    pub fn keyed(&self) -> bool {
        true
    }

    /// Takes `reference` and `measurement` in, sample by sample, running a frame each HOP and the finder each FIND.
    fn analyse(&mut self, sample_rate: u32, reference: &[f32], measurement: &[f32]) {
        if sample_rate == 0 || !self.run {
            return;
        }
        self.shape(sample_rate);
        let n = reference.len().min(measurement.len());
        for i in 0..n {
            self.ref_ring[self.at] = reference[i] as f64;
            self.meas_ring[self.at] = measurement[i] as f64;
            self.at = (self.at + 1) & (RING - 1);
            self.filled = (self.filled + 1).min(RING);
            self.since_hop += 1;
            self.since_find += 1;
            if self.auto && self.since_find >= FIND && self.filled >= FIND {
                self.since_find = 0;
                self.find();
            }
            if self.since_hop >= HOP {
                self.since_hop = 0;
                if self.filled >= FRAME + self.delay {
                    self.frame();
                }
            }
        }
    }

    /// Gives the ring sample `back` samples before the newest. Why: both rings are read by age.
    #[inline]
    fn age(&self, ring: &[f64], back: usize) -> f64 {
        ring[(self.at + RING - 1 - back) & (RING - 1)]
    }

    /// The delay finder: GCC-PHAT over the last FIND samples of each, averaged over the runs.
    fn find(&mut self) {
        let mut plan = self.plan.take().expect("planned");
        for k in 0..2 * FIND {
            let (r, m) = if k < FIND { (self.age(&self.ref_ring, FIND - 1 - k), self.age(&self.meas_ring, FIND - 1 - k)) } else { (0.0, 0.0) };
            self.fa[k] = Complex64::new(r, 0.0);
            self.fb[k] = Complex64::new(m, 0.0);
        }
        plan.ffwd.process_with_scratch(&mut self.fa, &mut plan.scratch);
        plan.ffwd.process_with_scratch(&mut self.fb, &mut plan.scratch);
        let w = if self.finds == 0 { 1.0 } else { 0.5 };
        self.finds += 1;
        let mut top = 0f64;
        for k in 0..2 * FIND {
            let g = self.fa[k].conj() * self.fb[k];
            let old = self.gacc[k];
            self.gacc[k] = old + (g - old) * w;
            top = top.max(self.gacc[k].norm());
        }
        if top <= 1e-20 {
            plan_back(self, plan);
            return;
        }
        for k in 0..2 * FIND {
            let g = self.gacc[k];
            let m = g.norm();
            // phase transform; a bin with nothing in it counts nothing
            self.fa[k] = if m > top * 1e-9 { g / m } else { Complex64::default() };
        }
        plan.finv.process_with_scratch(&mut self.fa, &mut plan.scratch);
        // the size of the correlation (a path that turns the polarity peaks negative)
        let r = |k: isize| -> f64 { self.fa[((k + 2 * FIND as isize) as usize) % (2 * FIND)].re.abs() };
        let (mut best, mut at) = (f64::MIN, 0isize);
        for k in -(MAX_AHEAD as isize)..(FIND as isize / 2) {
            let v = r(k);
            if v > best {
                best = v;
                at = k;
            }
        }
        // significant: well above the correlation's spread
        let rms = ((0..2 * FIND).map(|k| self.fa[k].re.powi(2)).sum::<f64>() / (2 * FIND) as f64).sqrt();
        if best > 8.0 * rms {
            let (y0, y1, y2) = (r(at - 1), best, r(at + 1));
            let d = y0 - 2.0 * y1 + y2;
            let off = if d.abs() > 1e-30 { (0.5 * (y0 - y2) / d).clamp(-0.5, 0.5) } else { 0.0 };
            let whole = at.max(0) as usize;
            if whole != self.delay || !self.found {
                self.delay = whole;
                self.clear_averages();
            }
            self.signed = at as f64 + off;
            self.frac = self.signed - whole as f64;
            self.found = true;
        }
        plan_back(self, plan);
    }

    /// One frame: both windowed, FFT, the averages, then the readings.
    fn frame(&mut self) {
        let mut plan = self.plan.take().expect("planned");
        for k in 0..FRAME {
            let back = FRAME - 1 - k;
            self.a[k] = Complex64::new(self.age(&self.ref_ring, back + self.delay) * plan.win[k], 0.0);
            self.b[k] = Complex64::new(self.age(&self.meas_ring, back) * plan.win[k], 0.0);
        }
        plan.fwd.process_with_scratch(&mut self.a, &mut plan.scratch);
        plan.fwd.process_with_scratch(&mut self.b, &mut plan.scratch);
        let alpha = (1.0 - (-(HOP as f64) / (self.avg_s as f64 * self.rate as f64)).exp()).max(1.0 / (self.frames + 1) as f64);
        self.frames += 1;
        for k in 0..=FRAME / 2 {
            let (x, y) = (self.a[k], self.b[k]);
            self.sxx[k] += alpha * (x.norm_sqr() - self.sxx[k]);
            self.syy[k] += alpha * (y.norm_sqr() - self.syy[k]);
            let old = self.sxy[k];
            self.sxy[k] = old + (x.conj() * y - old) * alpha;
        }
        self.readings(&mut plan);
        plan_back(self, plan);
    }

    /// The readings from the averages: the curves at the points, the mean coherence, the impulse response.
    fn readings(&mut self, plan: &mut Plan) {
        let df = self.rate as f64 / FRAME as f64;
        let top = self.sxx.iter().cloned().fold(0.0, f64::max);
        let (mut cs, mut cn) = (0.0, 0);
        // the fraction of a sample left of the delay, out of the phase
        let turn = |k: usize, frac: f64| Complex64::from_polar(1.0, 2.0 * PI * k as f64 * frac / FRAME as f64);
        for (p, f) in points().into_iter().enumerate() {
            let (lo, hi) = (f * 2f64.powf(-1.0 / 24.0) / df, f * 2f64.powf(1.0 / 24.0) / df);
            let (mut k0, mut k1) = (lo.ceil() as usize, (hi.floor() as usize).min(FRAME / 2));
            if k0 > k1 {
                k0 = ((f / df).round() as usize).min(FRAME / 2);
                k1 = k0;
            }
            let (mut xx, mut yy, mut xy) = (0.0, 0.0, Complex64::default());
            for k in k0..=k1 {
                xx += self.sxx[k];
                yy += self.syy[k];
                xy += self.sxy[k] * turn(k, self.frac);
            }
            if xx <= top * 1e-12 || top <= 0.0 || f > self.rate as f64 / 2.0 {
                self.mag[p] = None;
                self.phase[p] = None;
                self.coh[p] = None;
                continue;
            }
            let h = xy / xx;
            self.mag[p] = Some(20.0 * h.norm().max(1e-12).log10());
            self.phase[p] = Some(h.arg().to_degrees());
            let c = if yy > 0.0 { (xy.norm_sqr() / (xx * yy)).min(1.0) } else { 0.0 };
            self.coh[p] = Some(c);
            if (100.0..=10_000.0).contains(&f) {
                cs += c;
                cn += 1;
            }
        }
        self.coh_mean = if cn > 0 { Some(cs / cn as f64) } else { None };
        // the impulse response: H in every bin (nothing where the reference had nothing), back to time
        for k in 0..=FRAME / 2 {
            let h = if self.sxx[k] > top * 1e-10 && top > 0.0 { self.sxy[k] / self.sxx[k] } else { Complex64::default() };
            self.a[k] = h;
            if k > 0 && k < FRAME / 2 {
                self.a[FRAME - k] = h.conj();
            }
        }
        plan.inv.process_with_scratch(&mut self.a, &mut plan.scratch);
        for j in 0..IR_LEN {
            self.ir[j] = self.a[(j + FRAME - IR_BEFORE) % FRAME].re / FRAME as f64;
        }
    }

    /// The delay found, in samples (with its fraction; negative: the measurement is ahead). Why: the tests.
    pub fn delay_samples(&self) -> Option<f64> {
        self.found.then_some(self.signed)
    }

    /// The magnitude (dB), phase (°) and coherence at point `p`. Why: the tests.
    pub fn at(&self, p: usize) -> (Option<f64>, Option<f64>, Option<f64>) {
        (self.mag[p], self.phase[p], self.coh[p])
    }

    /// The impulse response shown (IR_BEFORE samples before the delay). Why: the tests.
    pub fn impulse(&self) -> &[f64] {
        &self.ir
    }

    /// The mean coherence, 100 Hz … 10 kHz. Why: the tests and the face's screen.
    pub fn coherence(&self) -> Option<f64> {
        self.coh_mean
    }

    /// The controls as JSON. Why: the face and the API read them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.run, "avg_s": self.avg_s, "auto": self.auto, "ch": self.ch, "view": self.view, "reset": false})
    }

    /// Changes the controls named in `c`, each checked; nothing changes when one is wrong. RESET (any value) starts
    /// the averages and the finder again. Why: the insert grammar.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut v = (self.run, self.avg_s, self.auto, self.ch, self.view);
        let mut reset = false;
        for (k, x) in c {
            match k.as_str() {
                "insert" => v.0 = x.as_bool().ok_or("insert must be true or false")?,
                "avg_s" => v.1 = num(k, x, AVG_S)?,
                "auto" => v.2 = x.as_bool().ok_or("auto must be true or false")?,
                "ch" => v.3 = num(k, x, CH)?.round() as usize,
                "view" => {
                    let w = x.as_f64().ok_or("view must be 0 or 1")?;
                    if w != 0.0 && w != 1.0 {
                        return Err("view must be 0 or 1".into());
                    }
                    v.4 = w as u8;
                }
                "reset" => reset = true,
                _ => return Err(format!("CM-15 has no control {k}")),
            }
        }
        let ch_changed = v.3 != self.ch;
        (self.run, self.avg_s, self.auto, self.ch, self.view) = v;
        if (reset || ch_changed) && self.plan.is_some() {
            self.restart();
        }
        Ok(())
    }

    /// The meters: RUN lamp, the delay (ms and samples, null until found), the mean coherence, and the curves at the
    /// 120 points (magnitude dB to 0.1, phase ° whole, coherence to 0.01; null where the reference has nothing) and
    /// the impulse response (to 0.001). Why: the face draws them; about 2.5 kB a poll.
    pub fn meters(&self) -> Value {
        let r = |x: Option<f64>, s: f64| x.map_or(Value::Null, |v| json!((v * s).round() / s));
        let ms = self.found.then(|| self.signed * 1000.0 / self.rate.max(1) as f64);
        json!({
            "lamp": self.run,
            "found": self.found,
            "delay_ms": r(ms, 100.0),
            "delay_samples": r(self.found.then_some(self.signed), 100.0),
            "coh_mean": r(self.coh_mean, 100.0),
            "frames": self.frames,
            "mag": self.mag.iter().map(|m| r(*m, 10.0)).collect::<Vec<_>>(),
            "phase": self.phase.iter().map(|m| r(*m, 1.0)).collect::<Vec<_>>(),
            "coh": self.coh.iter().map(|m| r(*m, 100.0)).collect::<Vec<_>>(),
            "ir": if self.frames > 0 { json!(self.ir.iter().map(|v| (v * 1000.0).round() / 1000.0).collect::<Vec<_>>()) } else { json!([]) },
        })
    }
}

/// Puts the plan back. Why: `find` and `frame` take it out to borrow it beside the buffers.
fn plan_back(m: &mut CM15, plan: Plan) {
    m.plan = Some(plan);
}

/// Why: a number setting, checked against the panel's range.
fn num(k: &str, v: &Value, (lo, hi): (f32, f32)) -> Result<f32, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))? as f32;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{k} must be {lo} … {hi}"));
    }
    Ok(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// A pink noise (white through the refined three-pole pink filter), as the Generators' pink. Why: the source of
    /// the done-when.
    pub fn pink(secs: f64, seed: u32) -> Vec<f32> {
        let mut s = seed;
        let mut b = [0.0f64; 7];
        (0..(secs * RATE as f64) as usize)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 17;
                s ^= s << 5;
                let w = (s as f64 / u32::MAX as f64) * 2.0 - 1.0;
                b[0] = 0.99886 * b[0] + w * 0.0555179;
                b[1] = 0.99332 * b[1] + w * 0.0750759;
                b[2] = 0.96900 * b[2] + w * 0.1538520;
                b[3] = 0.86650 * b[3] + w * 0.3104856;
                b[4] = 0.55000 * b[4] + w * 0.5329522;
                b[5] = -0.7616 * b[5] - w * 0.0168980;
                let y = b[0] + b[1] + b[2] + b[3] + b[4] + b[5] + b[6] + w * 0.5362;
                b[6] = w * 0.115926;
                (y * 0.05) as f32
            })
            .collect()
    }

    /// Delays `x` by `d` whole samples.
    fn delayed(x: &[f32], d: usize) -> Vec<f32> {
        (0..x.len()).map(|i| if i >= d { x[i - d] } else { 0.0 }).collect()
    }

    /// A peaking bell (RBJ cookbook) of `gain_db` at `hz`, Q `q`, run over `x`. Why: a known path to measure.
    fn bell(x: &[f32], hz: f64, q: f64, gain_db: f64) -> Vec<f32> {
        let a = 10f64.powf(gain_db / 40.0);
        let w = 2.0 * PI * hz / RATE as f64;
        let al = w.sin() / (2.0 * q);
        let (b0, b1, b2, a0, a1, a2) = (1.0 + al * a, -2.0 * w.cos(), 1.0 - al * a, 1.0 + al / a, -2.0 * w.cos(), 1.0 - al / a);
        let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
        x.iter()
            .map(|v| {
                let x0 = *v as f64;
                let y = (b0 * x0 + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2) / a0;
                x2 = x1;
                x1 = x0;
                y2 = y1;
                y1 = y;
                y as f32
            })
            .collect()
    }

    /// Runs `m` with `meas` as the flow and `refr` as the KEY, in 256-frame blocks; checks the audio is untouched.
    fn run(m: &mut CM15, refr: &[f32], meas: &[f32]) {
        let mut y = meas.to_vec();
        for (i, b) in y.chunks_mut(256).enumerate() {
            let k = &refr[i * 256..(i * 256 + b.len())];
            m.process_keyed(RATE, &mut [b], &[k]);
        }
        assert_eq!(&y[..], meas);
    }

    /// The done-when of XTM.WBSps.ca#137 on a known path: pink noise through a 10 ms delay and a +6 dB bell at 1 kHz
    /// reads 10.00 ms and +6 ± 0.3 dB at 1 kHz, coherence > 0.95 (at 1 kHz and on average 100 Hz … 10 kHz). With the
    /// Plugin-Core DLY-1K and M462 themselves: Ward-Beck-Plugin-Core inserts/tests/transfer.rs.
    #[test]
    fn ten_ms_and_a_6_db_bell_read_10_ms_and_6_db() {
        let src = pink(10.0, 11);
        let meas = bell(&delayed(&src, 480), 1000.0, 1.0, 6.0);
        let mut m = CM15::new();
        run(&mut m, &src, &meas);
        let d = m.delay_samples().expect("a delay found");
        let ms = m.meters()["delay_ms"].as_f64().unwrap();
        let (mag, ph, coh) = m.at(POINT_1K);
        eprintln!("delay {d:.3} samples = {ms} ms, 1 kHz {:.2} dB {:.1}°, coherence {:.4} (mean {:.4})", mag.unwrap(), ph.unwrap(), coh.unwrap(), m.coherence().unwrap());
        assert_eq!(ms, 10.0);
        assert!((d - 480.0).abs() < 0.05, "delay {d}");
        assert!((mag.unwrap() - 6.0).abs() <= 0.3, "1 kHz {:?} dB", mag);
        assert!(ph.unwrap().abs() < 3.0, "a bell has no phase at its centre: {:?}", ph);
        assert!(coh.unwrap() > 0.95 && m.coherence().unwrap() > 0.95);
        // the bell's skirt too: 2 octaves away it is within 0.3 dB of the bell's own response
        let (m250, _, _) = m.at(POINT_1K - 24);
        let w = 2.0 * PI * 250.0 / RATE as f64;
        let want = {
            let a = 10f64.powf(6.0 / 40.0);
            let al = (2.0 * PI * 1000.0 / RATE as f64).sin() / 2.0;
            let c = (2.0 * PI * 1000.0 / RATE as f64).cos();
            let (b, aa) = ([1.0 + al * a, -2.0 * c, 1.0 - al * a], [1.0 + al / a, -2.0 * c, 1.0 - al / a]);
            let h = |co: [f64; 3]| Complex64::new(co[0], 0.0) + Complex64::from_polar(co[1], -w) + Complex64::from_polar(co[2], -2.0 * w);
            20.0 * (h(b) / h(aa)).norm().log10()
        };
        assert!((m250.unwrap() - want).abs() < 0.3, "250 Hz {:?}, the bell gives {want:.2}", m250);
    }

    /// Unity (no KEY: the flow against itself): 0 dB, 0°, coherence 1, no delay, at every point from 30 Hz.
    #[test]
    fn itself_is_unity() {
        let src = pink(3.0, 5);
        let mut m = CM15::new();
        let mut y = src.clone();
        for b in y.chunks_mut(256) {
            m.process(RATE, &mut [b]);
        }
        assert_eq!(m.delay_samples(), Some(0.0));
        for p in 6..POINTS {
            let (mag, ph, coh) = m.at(p);
            assert!(mag.unwrap().abs() < 0.01 && ph.unwrap().abs() < 0.1 && coh.unwrap() > 0.9999, "point {p}: {mag:?} {ph:?} {coh:?}");
        }
    }

    /// −6 dB with the polarity turned: −6 dB, 180°; longer delays are found to the sample (25.71 ms, 104.17 ms).
    #[test]
    fn gain_polarity_and_long_delays() {
        let src = pink(6.0, 9);
        for d in [1234usize, 5000] {
            let meas: Vec<f32> = delayed(&src, d).iter().map(|v| -0.5 * v).collect();
            let mut m = CM15::new();
            run(&mut m, &src, &meas);
            assert!((m.delay_samples().unwrap() - d as f64).abs() < 0.05, "{d}: {:?}", m.delay_samples());
            let (mag, ph, _) = m.at(POINT_1K);
            assert!((mag.unwrap() + 6.02).abs() < 0.05, "{mag:?}");
            assert!((ph.unwrap().abs() - 180.0).abs() < 1.0, "{ph:?}");
        }
    }

    /// A delay between samples: 480.5 samples (an average of 480 and 481) reads 480.5 ± 0.1, and its phase is flat.
    #[test]
    fn a_delay_between_samples() {
        let src = pink(6.0, 3);
        let (d0, d1) = (delayed(&src, 480), delayed(&src, 481));
        let meas: Vec<f32> = d0.iter().zip(&d1).map(|(a, b)| 0.5 * (a + b)).collect();
        let mut m = CM15::new();
        run(&mut m, &src, &meas);
        let d = m.delay_samples().unwrap();
        assert!((d - 480.5).abs() < 0.1, "{d}");
        let (_, ph, _) = m.at(POINT_1K);
        assert!(ph.unwrap().abs() < 3.0, "{ph:?}");
    }

    /// The impulse response: a pure delay shows one sample of 1 at IR_BEFORE.
    #[test]
    fn impulse_response_of_a_delay() {
        let src = pink(4.0, 21);
        let mut m = CM15::new();
        run(&mut m, &src, &delayed(&src, 777));
        let ir = m.impulse();
        assert!((ir[IR_BEFORE] - 1.0).abs() < 0.02, "{}", ir[IR_BEFORE]);
        assert!(ir.iter().enumerate().filter(|(i, _)| *i != IR_BEFORE).all(|(_, v)| v.abs() < 0.02));
    }

    /// Another source in the measurement (uncorrelated noise as loud as the path's output) halves the coherence; noise
    /// alone has none.
    #[test]
    fn coherence_falls_with_another_source() {
        let src = pink(6.0, 31);
        let other = pink(6.0, 32);
        let meas: Vec<f32> = delayed(&src, 100).iter().zip(&other).map(|(a, b)| a + b).collect();
        let mut m = CM15::new();
        run(&mut m, &src, &meas);
        let c = m.coherence().unwrap();
        assert!((0.4..0.6).contains(&c), "half the output from the path: {c}");
        let mut m = CM15::new();
        m.set(json!({"auto": false}).as_object().unwrap()).unwrap();
        run(&mut m, &src, &other);
        assert!(m.coherence().unwrap() < 0.2, "{:?}", m.coherence());
        assert!(m.delay_samples().is_none());
    }

    /// RUN off freezes; RESET starts again; settings are checked.
    #[test]
    fn run_reset_and_settings() {
        let src = pink(2.0, 1);
        let mut m = CM15::new();
        run(&mut m, &src, &delayed(&src, 48));
        let before = m.meters();
        m.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        run(&mut m, &src, &src);
        let after = m.meters();
        for k in ["mag", "phase", "coh", "ir", "delay_ms", "frames"] {
            assert_eq!(after[k], before[k], "{k} froze");
        }
        assert_eq!(after["lamp"], json!(false));
        m.set(json!({"insert": true, "reset": true}).as_object().unwrap()).unwrap();
        assert!(m.delay_samples().is_none());
        assert_eq!(m.meters()["frames"], json!(0));
        assert!(m.set(json!({"avg_s": 0.1}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"view": 2}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"gain": 1}).as_object().unwrap()).is_err());
        assert_eq!(m.settings()["avg_s"], json!(3.0));
    }
}
