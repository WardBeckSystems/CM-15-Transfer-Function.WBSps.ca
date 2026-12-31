// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The averaged spectra of the frames: both powers and the cross spectrum.

use crate::{FRAME, HOP};
use rustfft::num_complex::Complex64;

/// What the frames add up to. Why: every reading comes from these.
#[derive(Default)]
pub(crate) struct Averages {
    pub(crate) reference_power: Vec<f64>,
    pub(crate) measurement_power: Vec<f64>,
    pub(crate) cross_spectrum: Vec<Complex64>,
    /// The frames taken in since the last start.
    pub(crate) frames: u64,
}

impl Averages {
    /// Empty averages, one place for each bin up to half the rate.
    pub(crate) fn allocated() -> Averages {
        Averages {
            reference_power: vec![0.0; FRAME / 2 + 1],
            measurement_power: vec![0.0; FRAME / 2 + 1],
            cross_spectrum: vec![Complex64::default(); FRAME / 2 + 1],
            frames: 0,
        }
    }

    /// Starts the averages again.
    pub(crate) fn clear(&mut self) {
        self.reference_power.iter_mut().for_each(|bin| *bin = 0.0);
        self.measurement_power.iter_mut().for_each(|bin| *bin = 0.0);
        self.cross_spectrum.iter_mut().for_each(|bin| *bin = Complex64::default());
        self.frames = 0;
    }

    /// Takes in the spectra of one frame, over `average_seconds` at `rate`.
    pub(crate) fn add(&mut self, reference_spectrum: &[Complex64], measurement_spectrum: &[Complex64], average_seconds: f32, rate: u32) {
        let alpha = (1.0 - (-(HOP as f64) / (average_seconds as f64 * rate as f64)).exp()).max(1.0 / (self.frames + 1) as f64);
        self.frames += 1;
        for bin in 0..=FRAME / 2 {
            let (reference, measurement) = (reference_spectrum[bin], measurement_spectrum[bin]);
            self.reference_power[bin] += alpha * (reference.norm_sqr() - self.reference_power[bin]);
            self.measurement_power[bin] += alpha * (measurement.norm_sqr() - self.measurement_power[bin]);
            let old = self.cross_spectrum[bin];
            self.cross_spectrum[bin] = old + (reference.conj() * measurement - old) * alpha;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Until the `AVG` time is reached, the average is the plain mean of the frames taken in.
    #[test]
    fn first_frames_are_a_plain_mean() {
        let mut averages = Averages::allocated();
        for level in [1.0, 2.0, 3.0] {
            let spectrum = vec![Complex64::new(level, 0.0); FRAME / 2 + 1];
            averages.add(&spectrum, &spectrum, 30.0, 48_000);
        }
        let mean_power = (1.0 + 4.0 + 9.0) / 3.0;
        assert!((averages.reference_power[100] - mean_power).abs() < 1e-9, "{}", averages.reference_power[100]);
        assert!((averages.cross_spectrum[100].re - mean_power).abs() < 1e-9);
    }
}
