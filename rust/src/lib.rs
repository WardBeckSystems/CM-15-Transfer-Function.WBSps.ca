// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! CM-15, the Transfer Function Analyser: what a path does to a signal, from the signal itself. REFERENCE (the KEY
//! flow: what goes in) against MEASUREMENT (the flow it receives: what comes out). On a broadcast job it aligns delay
//! towers and subs, checks a path end to end, times a remote: the delay, the magnitude, the phase, the coherence and
//! the impulse response.
//!
//! DSP (Digital Signal Processing) Modules Audit 2026-12-13 (2026|59), item 2.14, XTM.WBSps.ca#137 (user, 2026-12-04: "CM code Module should be
//! the model number"; 2026-12-13: "each deserves its own repo"). This repository's DSP, wrapped as a keyed insert by
//! Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks; the face stands in the XTM (Ward-Beck XTM console)'s
//! SCANALYZERS view, rack 3 (ANALYZERS ▸ SCANALYZERS). The audio passes through untouched. Any programme works as the
//! source; pink noise or a sweep from the Generators is quickest. Not a 1 millisecond job: frames of 16384.
//!
//! The signal (channel `CH` of each flow):
//!
//! 1. The delay finder (AUTO): every 0.68 seconds (32768 samples) the cross spectrum of the last 32768 samples of each,
//!    averaged over the runs, phase-transformed (generalised cross-correlation with phase transform: every frequency counts alike, so the peak is one sample
//!    wide whatever the source's colour or the path's equaliser); its peak, between samples by a parabola, is the delay
//!    (−21 … +341 milliseconds at 48 kilohertz). The reference is delayed by its whole samples before the next step; a new delay
//!    starts the averages again.
//! 2. Frames of 16384 (Hann, half overlapped, 2.9 hertz bins at 48 kilohertz): Sxx, Syy, Sxy averaged (`AVG` 0.5 … 30 seconds, the
//!    plain mean until the `AVG` time is reached).
//! 3. At 120 points, 1/12 octave apart (19.8 hertz … 19 kilohertz, one on 1 kilohertz): the sums over the point's bins give
//!    H = Sxy / Sxx (magnitude in decibels, phase in degrees, the fraction of a sample left of the delay taken out of the phase) and the
//!    coherence |Sxy|² / (Sxx Syy) (1: all of the output comes from the input; noise, reverb or another source lower it).
//! 4. The impulse response: the inverse FFT (Fast Fourier Transform) of H, 16 samples before the delay to 112 after.
//!
//! RUN off: the readings freeze. RESET: start the averages and the finder again.

use rustfft::num_complex::Complex64;
use rustfft::{Fft, FftPlanner};
use serde_json::{json, Map, Value};
use std::f64::consts::PI;
use std::sync::Arc;

/// The frame of the transfer function and its hop. Why: 2.9 hertz bins resolve a sub's response at 48 kilohertz.
pub const FRAME: usize = 16384;
const HOP: usize = FRAME / 2;
/// The delay finder's window, and the rings that hold both signals. Why: 32768 samples find delays up to 341 milliseconds
/// (a delay tower 117 metres away) with half the window still overlapping.
const FIND: usize = 32768;
const RING: usize = 65536;
/// The negative delays the finder looks at (the measurement ahead of the reference), samples.
const MOST_AHEAD: usize = 1024;
/// The points of the curves: 120, 1/12 octave apart.
pub const POINTS: usize = 120;
/// The point of the curves at 1 kilohertz.
pub const POINT_1_KILOHERTZ: usize = 68;
/// The samples of the impulse response shown before the delay.
pub const IMPULSE_RESPONSE_BEFORE: usize = 16;
/// The samples of the impulse response shown, in all.
pub const IMPULSE_RESPONSE_LENGTH: usize = 128;
/// The range of `AVG`, the averaging time in seconds. Why: `set` checks it, and the face draws it.
pub const AVERAGE_SECONDS_RANGE: (f32, f32) = (0.5, 30.0);
/// The range of `CH`, the channel of both flows.
pub const CHANNEL_RANGE: (f32, f32) = (1.0, 64.0);

/// Gives the frequencies of the points (hertz). Why: the face draws its axis from the same law.
pub fn points() -> Vec<f64> {
    (0..POINTS).map(|point_index| 1000.0 * 2f64.powf((point_index as f64 - POINT_1_KILOHERTZ as f64) / 12.0)).collect()
}

/// The FFTs (Fast Fourier Transforms) and the window. Why: planned once.
struct Plan {
    frame_forward: Arc<dyn Fft<f64>>,
    frame_inverse: Arc<dyn Fft<f64>>,
    finder_forward: Arc<dyn Fft<f64>>,
    finder_inverse: Arc<dyn Fft<f64>>,
    window: Vec<f64>,
    scratch: Vec<Complex64>,
}

impl Plan {
    fn new() -> Plan {
        let mut planner = FftPlanner::<f64>::new();
        let (frame_forward, frame_inverse, finder_forward, finder_inverse) =
            (planner.plan_fft_forward(FRAME), planner.plan_fft_inverse(FRAME), planner.plan_fft_forward(2 * FIND), planner.plan_fft_inverse(2 * FIND));
        let scratch_length = [&frame_forward, &frame_inverse, &finder_forward, &finder_inverse]
            .iter()
            .map(|transform| transform.get_inplace_scratch_len())
            .max()
            .unwrap_or(0);
        let window = (0..FRAME).map(|sample_index| 0.5 - 0.5 * (2.0 * PI * sample_index as f64 / FRAME as f64).cos()).collect();
        Plan { frame_forward, frame_inverse, finder_forward, finder_inverse, window, scratch: vec![Complex64::default(); scratch_length] }
    }
}

/// The CM-15 Transfer Function Analyser: RUN, `AVG`, AUTO, `CH`, VIEW (transfer function / impulse response), RESET. KEY = REFERENCE.
pub struct CM15 {
    run: bool,
    average_seconds: f32,
    auto: bool,
    channel: usize,
    view: u8,
    rate: u32,
    plan: Option<Plan>,
    reference_ring: Vec<f64>,
    measurement_ring: Vec<f64>,
    at: usize,
    filled: usize,
    since_hop: usize,
    since_find: usize,
    // the averages
    reference_power: Vec<f64>,
    measurement_power: Vec<f64>,
    cross_spectrum: Vec<Complex64>,
    frames: u64,
    finder_cross_spectrum: Vec<Complex64>,
    finds: u64,
    // the delay: whole samples (the reference is delayed by this) and the rest
    delay: usize,
    delay_fraction: f64,
    signed: f64,
    found: bool,
    // the readings
    magnitude: Vec<Option<f64>>,
    phase: Vec<Option<f64>>,
    coherence_at_points: Vec<Option<f64>>,
    impulse_response: Vec<f64>,
    coherence_mean: Option<f64>,
    reference_spectrum: Vec<Complex64>,
    measurement_spectrum: Vec<Complex64>,
    finder_reference: Vec<Complex64>,
    finder_measurement: Vec<Complex64>,
}

impl Default for CM15 {
    fn default() -> CM15 {
        CM15::new()
    }
}

impl CM15 {
    /// Running, `AVG` 3 seconds, AUTO on, channel 1, the transfer function shown.
    pub fn new() -> CM15 {
        CM15 {
            run: true,
            average_seconds: 3.0,
            auto: true,
            channel: 1,
            view: 0,
            rate: 0,
            plan: None,
            reference_ring: Vec::new(),
            measurement_ring: Vec::new(),
            at: 0,
            filled: 0,
            since_hop: 0,
            since_find: 0,
            reference_power: Vec::new(),
            measurement_power: Vec::new(),
            cross_spectrum: Vec::new(),
            frames: 0,
            finder_cross_spectrum: Vec::new(),
            finds: 0,
            delay: 0,
            delay_fraction: 0.0,
            signed: 0.0,
            found: false,
            magnitude: vec![None; POINTS],
            phase: vec![None; POINTS],
            coherence_at_points: vec![None; POINTS],
            impulse_response: vec![0.0; IMPULSE_RESPONSE_LENGTH],
            coherence_mean: None,
            reference_spectrum: Vec::new(),
            measurement_spectrum: Vec::new(),
            finder_reference: Vec::new(),
            finder_measurement: Vec::new(),
        }
    }

    /// Makes the buffers at a new rate. Why: `process` must not allocate in the steady state.
    fn shape(&mut self, rate: u32) {
        if rate == self.rate && self.plan.is_some() {
            return;
        }
        self.rate = rate;
        self.plan = Some(Plan::new());
        self.reference_ring = vec![0.0; RING];
        self.measurement_ring = vec![0.0; RING];
        self.reference_spectrum = vec![Complex64::default(); FRAME];
        self.measurement_spectrum = vec![Complex64::default(); FRAME];
        self.finder_reference = vec![Complex64::default(); 2 * FIND];
        self.finder_measurement = vec![Complex64::default(); 2 * FIND];
        self.reference_power = vec![0.0; FRAME / 2 + 1];
        self.measurement_power = vec![0.0; FRAME / 2 + 1];
        self.cross_spectrum = vec![Complex64::default(); FRAME / 2 + 1];
        self.finder_cross_spectrum = vec![Complex64::default(); 2 * FIND];
        self.restart();
    }

    /// Starts everything again: the rings, the averages, the finder, the readings. Why: RESET, a new rate.
    fn restart(&mut self) {
        self.at = 0;
        self.filled = 0;
        self.since_hop = 0;
        self.since_find = 0;
        self.reference_ring.iter_mut().for_each(|sample| *sample = 0.0);
        self.measurement_ring.iter_mut().for_each(|sample| *sample = 0.0);
        self.finder_cross_spectrum.iter_mut().for_each(|bin| *bin = Complex64::default());
        self.finds = 0;
        self.delay = 0;
        self.delay_fraction = 0.0;
        self.signed = 0.0;
        self.found = false;
        self.clear_averages();
    }

    /// Starts the averages again. Why: a new delay makes the old frames wrong.
    fn clear_averages(&mut self) {
        self.reference_power.iter_mut().for_each(|bin| *bin = 0.0);
        self.measurement_power.iter_mut().for_each(|bin| *bin = 0.0);
        self.cross_spectrum.iter_mut().for_each(|bin| *bin = Complex64::default());
        self.frames = 0;
        self.magnitude.iter_mut().for_each(|reading| *reading = None);
        self.phase.iter_mut().for_each(|reading| *reading = None);
        self.coherence_at_points.iter_mut().for_each(|reading| *reading = None);
        self.impulse_response.iter_mut().for_each(|sample| *sample = 0.0);
        self.coherence_mean = None;
    }

    /// Analyses without a KEY: the measurement against itself (H = 1, no delay). Why: the insert's plain call.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if channels.is_empty() {
            return;
        }
        let channel_index = (self.channel - 1).min(channels.len() - 1);
        // the same samples as reference and measurement
        let own: &[f32] = &channels[channel_index][..];
        self.analyse(sample_rate, own, own);
    }

    /// Analyses the MEASUREMENT (`channels`, the flow received) against the REFERENCE (`key`, the KEY flow); the audio is
    /// not changed. No allocation in the steady state.
    pub fn process_keyed(&mut self, sample_rate: u32, channels: &mut [&mut [f32]], key: &[&[f32]]) {
        if channels.is_empty() {
            return;
        }
        let channel_index = (self.channel - 1).min(channels.len() - 1);
        let measurement: &[f32] = &channels[channel_index][..];
        let reference = if key.is_empty() { measurement } else { key[(self.channel - 1).min(key.len() - 1)] };
        self.analyse(sample_rate, reference, measurement);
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
        let sample_count = reference.len().min(measurement.len());
        for sample_index in 0..sample_count {
            self.reference_ring[self.at] = reference[sample_index] as f64;
            self.measurement_ring[self.at] = measurement[sample_index] as f64;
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

    /// The delay finder: generalised cross-correlation with phase transform over the last FIND samples of each,
    /// averaged over the runs.
    fn find(&mut self) {
        let mut plan = self.plan.take().expect("planned");
        for bin in 0..2 * FIND {
            let (reference, measurement) = if bin < FIND {
                (self.age(&self.reference_ring, FIND - 1 - bin), self.age(&self.measurement_ring, FIND - 1 - bin))
            } else {
                (0.0, 0.0)
            };
            self.finder_reference[bin] = Complex64::new(reference, 0.0);
            self.finder_measurement[bin] = Complex64::new(measurement, 0.0);
        }
        plan.finder_forward.process_with_scratch(&mut self.finder_reference, &mut plan.scratch);
        plan.finder_forward.process_with_scratch(&mut self.finder_measurement, &mut plan.scratch);
        let weight = if self.finds == 0 { 1.0 } else { 0.5 };
        self.finds += 1;
        let mut top = 0f64;
        for bin in 0..2 * FIND {
            let cross = self.finder_reference[bin].conj() * self.finder_measurement[bin];
            let old = self.finder_cross_spectrum[bin];
            self.finder_cross_spectrum[bin] = old + (cross - old) * weight;
            top = top.max(self.finder_cross_spectrum[bin].norm());
        }
        if top <= 1e-20 {
            plan_back(self, plan);
            return;
        }
        for bin in 0..2 * FIND {
            let cross = self.finder_cross_spectrum[bin];
            let size = cross.norm();
            // phase transform; a bin with nothing in it counts nothing
            self.finder_reference[bin] = if size > top * 1e-9 { cross / size } else { Complex64::default() };
        }
        plan.finder_inverse.process_with_scratch(&mut self.finder_reference, &mut plan.scratch);
        // the size of the correlation (a path that turns the polarity peaks negative)
        let correlation = |lag: isize| -> f64 { self.finder_reference[((lag + 2 * FIND as isize) as usize) % (2 * FIND)].re.abs() };
        let (mut best, mut best_lag) = (f64::MIN, 0isize);
        for lag in -(MOST_AHEAD as isize)..(FIND as isize / 2) {
            let value = correlation(lag);
            if value > best {
                best = value;
                best_lag = lag;
            }
        }
        // significant: well above the correlation's spread
        let root_mean_square = ((0..2 * FIND).map(|bin| self.finder_reference[bin].re.powi(2)).sum::<f64>() / (2 * FIND) as f64).sqrt();
        if best > 8.0 * root_mean_square {
            let (before, peak, after) = (correlation(best_lag - 1), best, correlation(best_lag + 1));
            let curvature = before - 2.0 * peak + after;
            let offset = if curvature.abs() > 1e-30 { (0.5 * (before - after) / curvature).clamp(-0.5, 0.5) } else { 0.0 };
            let whole = best_lag.max(0) as usize;
            if whole != self.delay || !self.found {
                self.delay = whole;
                self.clear_averages();
            }
            self.signed = best_lag as f64 + offset;
            self.delay_fraction = self.signed - whole as f64;
            self.found = true;
        }
        plan_back(self, plan);
    }

    /// One frame: both windowed, FFT, the averages, then the readings.
    fn frame(&mut self) {
        let mut plan = self.plan.take().expect("planned");
        for bin in 0..FRAME {
            let back = FRAME - 1 - bin;
            self.reference_spectrum[bin] = Complex64::new(self.age(&self.reference_ring, back + self.delay) * plan.window[bin], 0.0);
            self.measurement_spectrum[bin] = Complex64::new(self.age(&self.measurement_ring, back) * plan.window[bin], 0.0);
        }
        plan.frame_forward.process_with_scratch(&mut self.reference_spectrum, &mut plan.scratch);
        plan.frame_forward.process_with_scratch(&mut self.measurement_spectrum, &mut plan.scratch);
        let alpha = (1.0 - (-(HOP as f64) / (self.average_seconds as f64 * self.rate as f64)).exp()).max(1.0 / (self.frames + 1) as f64);
        self.frames += 1;
        for bin in 0..=FRAME / 2 {
            let (reference, measurement) = (self.reference_spectrum[bin], self.measurement_spectrum[bin]);
            self.reference_power[bin] += alpha * (reference.norm_sqr() - self.reference_power[bin]);
            self.measurement_power[bin] += alpha * (measurement.norm_sqr() - self.measurement_power[bin]);
            let old = self.cross_spectrum[bin];
            self.cross_spectrum[bin] = old + (reference.conj() * measurement - old) * alpha;
        }
        self.readings(&mut plan);
        plan_back(self, plan);
    }

    /// The readings from the averages: the curves at the points, the mean coherence, the impulse response.
    fn readings(&mut self, plan: &mut Plan) {
        let bin_width = self.rate as f64 / FRAME as f64;
        let top = self.reference_power.iter().cloned().fold(0.0, f64::max);
        let (mut coherence_sum, mut coherence_count) = (0.0, 0);
        // the fraction of a sample left of the delay, out of the phase
        let turn = |bin: usize, fraction: f64| Complex64::from_polar(1.0, 2.0 * PI * bin as f64 * fraction / FRAME as f64);
        for (point_index, frequency) in points().into_iter().enumerate() {
            let (low, high) = (frequency * 2f64.powf(-1.0 / 24.0) / bin_width, frequency * 2f64.powf(1.0 / 24.0) / bin_width);
            let (mut first_bin, mut last_bin) = (low.ceil() as usize, (high.floor() as usize).min(FRAME / 2));
            if first_bin > last_bin {
                first_bin = ((frequency / bin_width).round() as usize).min(FRAME / 2);
                last_bin = first_bin;
            }
            let (mut reference_sum, mut measurement_sum, mut cross_sum) = (0.0, 0.0, Complex64::default());
            for bin in first_bin..=last_bin {
                reference_sum += self.reference_power[bin];
                measurement_sum += self.measurement_power[bin];
                cross_sum += self.cross_spectrum[bin] * turn(bin, self.delay_fraction);
            }
            if reference_sum <= top * 1e-12 || top <= 0.0 || frequency > self.rate as f64 / 2.0 {
                self.magnitude[point_index] = None;
                self.phase[point_index] = None;
                self.coherence_at_points[point_index] = None;
                continue;
            }
            let transfer = cross_sum / reference_sum;
            self.magnitude[point_index] = Some(20.0 * transfer.norm().max(1e-12).log10());
            self.phase[point_index] = Some(transfer.arg().to_degrees());
            let coherence = if measurement_sum > 0.0 { (cross_sum.norm_sqr() / (reference_sum * measurement_sum)).min(1.0) } else { 0.0 };
            self.coherence_at_points[point_index] = Some(coherence);
            if (100.0..=10_000.0).contains(&frequency) {
                coherence_sum += coherence;
                coherence_count += 1;
            }
        }
        self.coherence_mean = if coherence_count > 0 { Some(coherence_sum / coherence_count as f64) } else { None };
        // the impulse response: H in every bin (nothing where the reference had nothing), back to time
        for bin in 0..=FRAME / 2 {
            let transfer = if self.reference_power[bin] > top * 1e-10 && top > 0.0 { self.cross_spectrum[bin] / self.reference_power[bin] } else { Complex64::default() };
            self.reference_spectrum[bin] = transfer;
            if bin > 0 && bin < FRAME / 2 {
                self.reference_spectrum[FRAME - bin] = transfer.conj();
            }
        }
        plan.frame_inverse.process_with_scratch(&mut self.reference_spectrum, &mut plan.scratch);
        for sample_index in 0..IMPULSE_RESPONSE_LENGTH {
            self.impulse_response[sample_index] = self.reference_spectrum[(sample_index + FRAME - IMPULSE_RESPONSE_BEFORE) % FRAME].re / FRAME as f64;
        }
    }

    /// The delay found, in samples (with its fraction; negative: the measurement is ahead). Why: the tests.
    pub fn delay_samples(&self) -> Option<f64> {
        self.found.then_some(self.signed)
    }

    /// The magnitude (decibels), phase (degrees) and coherence at point `point_index`. Why: the tests.
    pub fn at(&self, point_index: usize) -> (Option<f64>, Option<f64>, Option<f64>) {
        (self.magnitude[point_index], self.phase[point_index], self.coherence_at_points[point_index])
    }

    /// The impulse response shown (`IMPULSE_RESPONSE_BEFORE` samples before the delay). Why: the tests.
    pub fn impulse(&self) -> &[f64] {
        &self.impulse_response
    }

    /// The mean coherence, 100 hertz … 10 kilohertz. Why: the tests and the face's screen.
    pub fn coherence(&self) -> Option<f64> {
        self.coherence_mean
    }

    /// The controls as JSON (JavaScript Object Notation). Why: the face and the API (Application Programming Interface)
    /// read them. The keys are the face's wire names.
    pub fn settings(&self) -> Value {
        json!({"insert": self.run, "avg_s": self.average_seconds, "auto": self.auto, "ch": self.channel, "view": self.view, "reset": false})
    }

    /// Changes the controls named in `controls`, each checked; nothing changes when one is wrong. RESET (any value)
    /// starts the averages and the finder again. Why: the insert grammar.
    pub fn set(&mut self, controls: &Map<String, Value>) -> Result<(), String> {
        let (mut run, mut average_seconds, mut auto, mut channel, mut view) = (self.run, self.average_seconds, self.auto, self.channel, self.view);
        let mut reset = false;
        for (name, value) in controls {
            match name.as_str() {
                "insert" => run = value.as_bool().ok_or("insert must be true or false")?,
                "avg_s" => average_seconds = number(name, value, AVERAGE_SECONDS_RANGE)?,
                "auto" => auto = value.as_bool().ok_or("auto must be true or false")?,
                "ch" => channel = number(name, value, CHANNEL_RANGE)?.round() as usize,
                "view" => {
                    let wanted = value.as_f64().ok_or("view must be 0 or 1")?;
                    if wanted != 0.0 && wanted != 1.0 {
                        return Err("view must be 0 or 1".into());
                    }
                    view = wanted as u8;
                }
                "reset" => reset = true,
                _ => return Err(format!("CM-15 has no control {name}")),
            }
        }
        let channel_changed = channel != self.channel;
        (self.run, self.average_seconds, self.auto, self.channel, self.view) = (run, average_seconds, auto, channel, view);
        if (reset || channel_changed) && self.plan.is_some() {
            self.restart();
        }
        Ok(())
    }

    /// The meters: RUN lamp, the delay (milliseconds and samples, null until found), the mean coherence, and the curves
    /// at the 120 points (magnitude in decibels to 0.1, phase in whole degrees, coherence to 0.01; null where the
    /// reference has nothing) and the impulse response (to 0.001). Why: the face draws them; about 2.5 kilobytes a poll.
    /// The keys are the face's wire names.
    pub fn meters(&self) -> Value {
        let rounded = |reading: Option<f64>, steps: f64| reading.map_or(Value::Null, |value| json!((value * steps).round() / steps));
        let milliseconds = self.found.then(|| self.signed * 1000.0 / self.rate.max(1) as f64);
        json!({
            "lamp": self.run,
            "found": self.found,
            "delay_ms": rounded(milliseconds, 100.0),
            "delay_samples": rounded(self.found.then_some(self.signed), 100.0),
            "coh_mean": rounded(self.coherence_mean, 100.0),
            "frames": self.frames,
            "mag": self.magnitude.iter().map(|reading| rounded(*reading, 10.0)).collect::<Vec<_>>(),
            "phase": self.phase.iter().map(|reading| rounded(*reading, 1.0)).collect::<Vec<_>>(),
            "coh": self.coherence_at_points.iter().map(|reading| rounded(*reading, 100.0)).collect::<Vec<_>>(),
            "ir": if self.frames > 0 { json!(self.impulse_response.iter().map(|sample| (sample * 1000.0).round() / 1000.0).collect::<Vec<_>>()) } else { json!([]) },
        })
    }
}

/// Puts the plan back. Why: `find` and `frame` take it out to borrow it beside the buffers.
fn plan_back(analyser: &mut CM15, plan: Plan) {
    analyser.plan = Some(plan);
}

/// Why: a number setting, checked against the panel's range.
fn number(name: &str, value: &Value, (lowest, highest): (f32, f32)) -> Result<f32, String> {
    let wanted = value.as_f64().ok_or_else(|| format!("{name} must be a number"))? as f32;
    if !(lowest..=highest).contains(&wanted) {
        return Err(format!("{name} must be {lowest} … {highest}"));
    }
    Ok(wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// A pink noise (white through the refined three-pole pink filter), as the Generators' pink. Why: the source of
    /// the done-when.
    pub fn pink(seconds: f64, seed: u32) -> Vec<f32> {
        let mut noise_state = seed;
        let mut pole_states = [0.0f64; 7];
        (0..(seconds * RATE as f64) as usize)
            .map(|_| {
                noise_state ^= noise_state << 13;
                noise_state ^= noise_state >> 17;
                noise_state ^= noise_state << 5;
                let white = (noise_state as f64 / u32::MAX as f64) * 2.0 - 1.0;
                pole_states[0] = 0.99886 * pole_states[0] + white * 0.0555179;
                pole_states[1] = 0.99332 * pole_states[1] + white * 0.0750759;
                pole_states[2] = 0.96900 * pole_states[2] + white * 0.1538520;
                pole_states[3] = 0.86650 * pole_states[3] + white * 0.3104856;
                pole_states[4] = 0.55000 * pole_states[4] + white * 0.5329522;
                pole_states[5] = -0.7616 * pole_states[5] - white * 0.0168980;
                let pink = pole_states[0] + pole_states[1] + pole_states[2] + pole_states[3] + pole_states[4] + pole_states[5] + pole_states[6] + white * 0.5362;
                pole_states[6] = white * 0.115926;
                (pink * 0.05) as f32
            })
            .collect()
    }

    /// Delays `signal` by `delay` whole samples.
    fn delayed(signal: &[f32], delay: usize) -> Vec<f32> {
        (0..signal.len()).map(|sample_index| if sample_index >= delay { signal[sample_index - delay] } else { 0.0 }).collect()
    }

    /// A peaking bell (Robert Bristow-Johnson's cookbook) of `gain_decibels` at `centre_hertz`, quality `quality`, run
    /// over `signal`. Why: a known path to measure.
    fn bell(signal: &[f32], centre_hertz: f64, quality: f64, gain_decibels: f64) -> Vec<f32> {
        let amplitude = 10f64.powf(gain_decibels / 40.0);
        let angular_frequency = 2.0 * PI * centre_hertz / RATE as f64;
        let alpha = angular_frequency.sin() / (2.0 * quality);
        let (numerator_0, numerator_1, numerator_2, denominator_0, denominator_1, denominator_2) = (
            1.0 + alpha * amplitude,
            -2.0 * angular_frequency.cos(),
            1.0 - alpha * amplitude,
            1.0 + alpha / amplitude,
            -2.0 * angular_frequency.cos(),
            1.0 - alpha / amplitude,
        );
        let (mut input_1, mut input_2, mut output_1, mut output_2) = (0.0, 0.0, 0.0, 0.0);
        signal
            .iter()
            .map(|sample| {
                let input = *sample as f64;
                let output = (numerator_0 * input + numerator_1 * input_1 + numerator_2 * input_2 - denominator_1 * output_1 - denominator_2 * output_2) / denominator_0;
                input_2 = input_1;
                input_1 = input;
                output_2 = output_1;
                output_1 = output;
                output as f32
            })
            .collect()
    }

    /// Runs `analyser` with `measurement` as the flow and `reference` as the KEY, in 256-frame blocks; checks the
    /// audio is untouched.
    fn run(analyser: &mut CM15, reference: &[f32], measurement: &[f32]) {
        let mut through = measurement.to_vec();
        for (block_index, block) in through.chunks_mut(256).enumerate() {
            let key = &reference[block_index * 256..(block_index * 256 + block.len())];
            analyser.process_keyed(RATE, &mut [block], &[key]);
        }
        assert_eq!(&through[..], measurement);
    }

    /// The done-when of XTM.WBSps.ca#137 on a known path: pink noise through a 10 millisecond delay and a +6 decibel
    /// bell at 1 kilohertz reads 10.00 milliseconds and +6 ± 0.3 decibels at 1 kilohertz, coherence > 0.95 (at 1
    /// kilohertz and on average 100 hertz … 10 kilohertz). With the Plugin-Core M423K and M462 themselves:
    /// Ward-Beck-Plugin-Core inserts/tests/transfer.rs.
    #[test]
    fn ten_milliseconds_and_6_decibel_bell_read_10_milliseconds_and_6_decibels() {
        let source = pink(10.0, 11);
        let measurement = bell(&delayed(&source, 480), 1000.0, 1.0, 6.0);
        let mut analyser = CM15::new();
        run(&mut analyser, &source, &measurement);
        let delay = analyser.delay_samples().expect("a delay found");
        let milliseconds = analyser.meters()["delay_ms"].as_f64().unwrap();
        let (magnitude, phase, coherence) = analyser.at(POINT_1_KILOHERTZ);
        eprintln!(
            "delay {delay:.3} samples = {milliseconds} ms, 1 kHz {:.2} dB {:.1}°, coherence {:.4} (mean {:.4})",
            magnitude.unwrap(),
            phase.unwrap(),
            coherence.unwrap(),
            analyser.coherence().unwrap()
        );
        assert_eq!(milliseconds, 10.0);
        assert!((delay - 480.0).abs() < 0.05, "delay {delay}");
        assert!((magnitude.unwrap() - 6.0).abs() <= 0.3, "1 kHz {:?} dB", magnitude);
        assert!(phase.unwrap().abs() < 3.0, "a bell has no phase at its centre: {:?}", phase);
        assert!(coherence.unwrap() > 0.95 && analyser.coherence().unwrap() > 0.95);
        // the bell's skirt too: 2 octaves away it is within 0.3 decibels of the bell's own response
        let (magnitude_at_250, _, _) = analyser.at(POINT_1_KILOHERTZ - 24);
        let angular_250 = 2.0 * PI * 250.0 / RATE as f64;
        let want = {
            let amplitude = 10f64.powf(6.0 / 40.0);
            let alpha = (2.0 * PI * 1000.0 / RATE as f64).sin() / 2.0;
            let cosine = (2.0 * PI * 1000.0 / RATE as f64).cos();
            let (numerator, denominator) =
                ([1.0 + alpha * amplitude, -2.0 * cosine, 1.0 - alpha * amplitude], [1.0 + alpha / amplitude, -2.0 * cosine, 1.0 - alpha / amplitude]);
            let response = |coefficients: [f64; 3]| {
                Complex64::new(coefficients[0], 0.0) + Complex64::from_polar(coefficients[1], -angular_250) + Complex64::from_polar(coefficients[2], -2.0 * angular_250)
            };
            20.0 * (response(numerator) / response(denominator)).norm().log10()
        };
        assert!((magnitude_at_250.unwrap() - want).abs() < 0.3, "250 Hz {:?}, the bell gives {want:.2}", magnitude_at_250);
    }

    /// Unity (no KEY: the flow against itself): 0 decibels, 0 degrees, coherence 1, no delay, at every point from 30 hertz.
    #[test]
    fn itself_is_unity() {
        let source = pink(3.0, 5);
        let mut analyser = CM15::new();
        let mut through = source.clone();
        for block in through.chunks_mut(256) {
            analyser.process(RATE, &mut [block]);
        }
        assert_eq!(analyser.delay_samples(), Some(0.0));
        for point_index in 6..POINTS {
            let (magnitude, phase, coherence) = analyser.at(point_index);
            assert!(
                magnitude.unwrap().abs() < 0.01 && phase.unwrap().abs() < 0.1 && coherence.unwrap() > 0.9999,
                "point {point_index}: {magnitude:?} {phase:?} {coherence:?}"
            );
        }
    }

    /// −6 decibels with the polarity turned: −6 decibels, 180 degrees; longer delays are found to the sample (25.71
    /// milliseconds, 104.17 milliseconds).
    #[test]
    fn gain_polarity_and_long_delays() {
        let source = pink(6.0, 9);
        for delay in [1234usize, 5000] {
            let measurement: Vec<f32> = delayed(&source, delay).iter().map(|sample| -0.5 * sample).collect();
            let mut analyser = CM15::new();
            run(&mut analyser, &source, &measurement);
            assert!((analyser.delay_samples().unwrap() - delay as f64).abs() < 0.05, "{delay}: {:?}", analyser.delay_samples());
            let (magnitude, phase, _) = analyser.at(POINT_1_KILOHERTZ);
            assert!((magnitude.unwrap() + 6.02).abs() < 0.05, "{magnitude:?}");
            assert!((phase.unwrap().abs() - 180.0).abs() < 1.0, "{phase:?}");
        }
    }

    /// A delay between samples: 480.5 samples (an average of 480 and 481) reads 480.5 ± 0.1, and its phase is flat.
    #[test]
    fn delay_between_samples() {
        let source = pink(6.0, 3);
        let (delayed_480, delayed_481) = (delayed(&source, 480), delayed(&source, 481));
        let measurement: Vec<f32> = delayed_480.iter().zip(&delayed_481).map(|(early, late)| 0.5 * (early + late)).collect();
        let mut analyser = CM15::new();
        run(&mut analyser, &source, &measurement);
        let delay = analyser.delay_samples().unwrap();
        assert!((delay - 480.5).abs() < 0.1, "{delay}");
        let (_, phase, _) = analyser.at(POINT_1_KILOHERTZ);
        assert!(phase.unwrap().abs() < 3.0, "{phase:?}");
    }

    /// The impulse response: a pure delay shows one sample of 1 at `IMPULSE_RESPONSE_BEFORE`.
    #[test]
    fn impulse_response_of_delay() {
        let source = pink(4.0, 21);
        let mut analyser = CM15::new();
        run(&mut analyser, &source, &delayed(&source, 777));
        let impulse_response = analyser.impulse();
        assert!((impulse_response[IMPULSE_RESPONSE_BEFORE] - 1.0).abs() < 0.02, "{}", impulse_response[IMPULSE_RESPONSE_BEFORE]);
        assert!(impulse_response
            .iter()
            .enumerate()
            .filter(|(sample_index, _)| *sample_index != IMPULSE_RESPONSE_BEFORE)
            .all(|(_, sample)| sample.abs() < 0.02));
    }

    /// Another source in the measurement (uncorrelated noise as loud as the path's output) halves the coherence; noise
    /// alone has none.
    #[test]
    fn coherence_falls_with_another_source() {
        let source = pink(6.0, 31);
        let other = pink(6.0, 32);
        let measurement: Vec<f32> = delayed(&source, 100).iter().zip(&other).map(|(path, noise)| path + noise).collect();
        let mut analyser = CM15::new();
        run(&mut analyser, &source, &measurement);
        let coherence = analyser.coherence().unwrap();
        assert!((0.4..0.6).contains(&coherence), "half the output from the path: {coherence}");
        let mut analyser = CM15::new();
        analyser.set(json!({"auto": false}).as_object().unwrap()).unwrap();
        run(&mut analyser, &source, &other);
        assert!(analyser.coherence().unwrap() < 0.2, "{:?}", analyser.coherence());
        assert!(analyser.delay_samples().is_none());
    }

    /// RUN off freezes; RESET starts again; settings are checked.
    #[test]
    fn run_reset_and_settings() {
        let source = pink(2.0, 1);
        let mut analyser = CM15::new();
        run(&mut analyser, &source, &delayed(&source, 48));
        let before = analyser.meters();
        analyser.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        run(&mut analyser, &source, &source);
        let after = analyser.meters();
        for key in ["mag", "phase", "coh", "ir", "delay_ms", "frames"] {
            assert_eq!(after[key], before[key], "{key} froze");
        }
        assert_eq!(after["lamp"], json!(false));
        analyser.set(json!({"insert": true, "reset": true}).as_object().unwrap()).unwrap();
        assert!(analyser.delay_samples().is_none());
        assert_eq!(analyser.meters()["frames"], json!(0));
        assert!(analyser.set(json!({"avg_s": 0.1}).as_object().unwrap()).is_err());
        assert!(analyser.set(json!({"view": 2}).as_object().unwrap()).is_err());
        assert!(analyser.set(json!({"gain": 1}).as_object().unwrap()).is_err());
        assert_eq!(analyser.settings()["avg_s"], json!(3.0));
    }
}
