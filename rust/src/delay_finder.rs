// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The delay finder (AUTO): how many samples the MEASUREMENT stands behind the REFERENCE.

use crate::sample_rings::SampleRings;
use crate::{Plan, FIND, MOST_AHEAD};
use rustfft::num_complex::Complex64;

/// The finder's averaged cross spectrum and the delay it found.
#[derive(Default)]
pub(crate) struct DelayFinder {
    cross_spectrum: Vec<Complex64>,
    finds: u64,
    /// The whole samples of the delay: the REFERENCE is delayed by these.
    pub(crate) delay: usize,
    /// The rest of the delay, a part of a sample.
    pub(crate) delay_fraction: f64,
    /// The delay with its fraction; negative: the measurement is ahead.
    pub(crate) signed: f64,
    pub(crate) found: bool,
}

impl DelayFinder {
    /// A finder with nothing found, its cross spectrum at full length.
    pub(crate) fn allocated() -> DelayFinder {
        DelayFinder { cross_spectrum: vec![Complex64::default(); 2 * FIND], ..DelayFinder::default() }
    }

    /// Forgets the delay and the average.
    pub(crate) fn restart(&mut self) {
        self.cross_spectrum.iter_mut().for_each(|bin| *bin = Complex64::default());
        self.finds = 0;
        self.delay = 0;
        self.delay_fraction = 0.0;
        self.signed = 0.0;
        self.found = false;
    }

    /// Generalised cross-correlation with phase transform over the last FIND samples of each, averaged over the runs.
    /// Gives true when the whole samples of the delay are new. Why: the old frames are then wrong.
    pub(crate) fn find(&mut self, rings: &SampleRings, plan: &mut Plan) -> bool {
        for bin in 0..2 * FIND {
            let (reference, measurement) = if bin < FIND {
                (rings.reference(FIND - 1 - bin), rings.measurement(FIND - 1 - bin))
            } else {
                (0.0, 0.0)
            };
            plan.finder_reference[bin] = Complex64::new(reference, 0.0);
            plan.finder_measurement[bin] = Complex64::new(measurement, 0.0);
        }
        plan.finder_forward.process_with_scratch(&mut plan.finder_reference, &mut plan.scratch);
        plan.finder_forward.process_with_scratch(&mut plan.finder_measurement, &mut plan.scratch);
        let weight = if self.finds == 0 { 1.0 } else { 0.5 };
        self.finds += 1;
        let mut top = 0f64;
        for bin in 0..2 * FIND {
            let cross = plan.finder_reference[bin].conj() * plan.finder_measurement[bin];
            let old = self.cross_spectrum[bin];
            self.cross_spectrum[bin] = old + (cross - old) * weight;
            top = top.max(self.cross_spectrum[bin].norm());
        }
        if top <= 1e-20 {
            return false;
        }
        for bin in 0..2 * FIND {
            let cross = self.cross_spectrum[bin];
            let size = cross.norm();
            // phase transform; a bin with nothing in it counts nothing
            plan.finder_reference[bin] = if size > top * 1e-9 { cross / size } else { Complex64::default() };
        }
        plan.finder_inverse.process_with_scratch(&mut plan.finder_reference, &mut plan.scratch);
        let mut moved = false;
        // the size of the correlation (a path that turns the polarity peaks negative)
        let correlation = |lag: isize| -> f64 { plan.finder_reference[((lag + 2 * FIND as isize) as usize) % (2 * FIND)].re.abs() };
        let (mut best, mut best_lag) = (f64::MIN, 0isize);
        for lag in -(MOST_AHEAD as isize)..(FIND as isize / 2) {
            let value = correlation(lag);
            if value > best {
                best = value;
                best_lag = lag;
            }
        }
        // significant: well above the correlation's spread
        let root_mean_square = ((0..2 * FIND).map(|bin| plan.finder_reference[bin].re.powi(2)).sum::<f64>() / (2 * FIND) as f64).sqrt();
        if best > 8.0 * root_mean_square {
            let (before, peak, after) = (correlation(best_lag - 1), best, correlation(best_lag + 1));
            let curvature = before - 2.0 * peak + after;
            let offset = if curvature.abs() > 1e-30 { (0.5 * (before - after) / curvature).clamp(-0.5, 0.5) } else { 0.0 };
            let whole = best_lag.max(0) as usize;
            if whole != self.delay || !self.found {
                self.delay = whole;
                moved = true;
            }
            self.signed = best_lag as f64 + offset;
            self.delay_fraction = self.signed - whole as f64;
            self.found = true;
        }
        moved
    }
}
