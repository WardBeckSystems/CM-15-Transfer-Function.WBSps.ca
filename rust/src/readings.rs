// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The readings from the averages: the curves at the points, the mean coherence, the impulse response.

use crate::averages::Averages;
use crate::{point_frequency, Plan, FRAME, IMPULSE_RESPONSE_BEFORE, IMPULSE_RESPONSE_LENGTH, POINTS};
use rustfft::num_complex::Complex64;
use std::f64::consts::PI;

/// What the face and the tests read. None: the reference has nothing there.
pub(crate) struct Readings {
    pub(crate) magnitude: Vec<Option<f64>>,
    pub(crate) phase: Vec<Option<f64>>,
    pub(crate) coherence_at_points: Vec<Option<f64>>,
    pub(crate) impulse_response: Vec<f64>,
    pub(crate) coherence_mean: Option<f64>,
}

impl Readings {
    /// No reading at any point. Why: the face asks before the first frame.
    pub(crate) fn new() -> Readings {
        Readings {
            magnitude: vec![None; POINTS],
            phase: vec![None; POINTS],
            coherence_at_points: vec![None; POINTS],
            impulse_response: vec![0.0; IMPULSE_RESPONSE_LENGTH],
            coherence_mean: None,
        }
    }

    /// Empties every reading.
    pub(crate) fn clear(&mut self) {
        self.magnitude.iter_mut().for_each(|reading| *reading = None);
        self.phase.iter_mut().for_each(|reading| *reading = None);
        self.coherence_at_points.iter_mut().for_each(|reading| *reading = None);
        self.impulse_response.iter_mut().for_each(|sample| *sample = 0.0);
        self.coherence_mean = None;
    }

    /// Reads the averages. `plan.reference_spectrum` is overwritten: the inverse FFT (Fast Fourier Transform) of the
    /// impulse response runs in it.
    pub(crate) fn update(&mut self, averages: &Averages, delay_fraction: f64, rate: u32, plan: &mut Plan) {
        let bin_width = rate as f64 / FRAME as f64;
        let top = averages.reference_power.iter().cloned().fold(0.0, f64::max);
        let (mut coherence_sum, mut coherence_count) = (0.0, 0);
        // the fraction of a sample left of the delay, out of the phase
        let turn = |bin: usize, fraction: f64| Complex64::from_polar(1.0, 2.0 * PI * bin as f64 * fraction / FRAME as f64);
        for (point_index, frequency) in (0..POINTS).map(point_frequency).enumerate() {
            let (low, high) = (frequency * 2f64.powf(-1.0 / 24.0) / bin_width, frequency * 2f64.powf(1.0 / 24.0) / bin_width);
            let (mut first_bin, mut last_bin) = (low.ceil() as usize, (high.floor() as usize).min(FRAME / 2));
            if first_bin > last_bin {
                first_bin = ((frequency / bin_width).round() as usize).min(FRAME / 2);
                last_bin = first_bin;
            }
            let (mut reference_sum, mut measurement_sum, mut cross_sum) = (0.0, 0.0, Complex64::default());
            for bin in first_bin..=last_bin {
                reference_sum += averages.reference_power[bin];
                measurement_sum += averages.measurement_power[bin];
                cross_sum += averages.cross_spectrum[bin] * turn(bin, delay_fraction);
            }
            if reference_sum <= top * 1e-12 || top <= 0.0 || frequency > rate as f64 / 2.0 {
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
            let transfer = if averages.reference_power[bin] > top * 1e-10 && top > 0.0 { averages.cross_spectrum[bin] / averages.reference_power[bin] } else { Complex64::default() };
            plan.reference_spectrum[bin] = transfer;
            if bin > 0 && bin < FRAME / 2 {
                plan.reference_spectrum[FRAME - bin] = transfer.conj();
            }
        }
        plan.frame_inverse.process_with_scratch(&mut plan.reference_spectrum, &mut plan.scratch);
        for sample_index in 0..IMPULSE_RESPONSE_LENGTH {
            self.impulse_response[sample_index] = plan.reference_spectrum[(sample_index + FRAME - IMPULSE_RESPONSE_BEFORE) % FRAME].re / FRAME as f64;
        }
    }
}
