// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The rings that hold the last samples of the REFERENCE and the MEASUREMENT, and the counts that pace the work.

use crate::RING;

/// Both signals, read by age, and how far the next frame and the next find are.
#[derive(Default)]
pub(crate) struct SampleRings {
    reference: Vec<f64>,
    measurement: Vec<f64>,
    write_position: usize,
    /// The samples held, up to the length of a ring.
    pub(crate) filled: usize,
    /// The samples since the last frame.
    pub(crate) since_hop: usize,
    /// The samples since the last run of the delay finder.
    pub(crate) since_find: usize,
}

impl SampleRings {
    /// Empty rings at their full length. Why: `process` must not allocate in the steady state.
    pub(crate) fn allocated() -> SampleRings {
        SampleRings { reference: vec![0.0; RING], measurement: vec![0.0; RING], ..SampleRings::default() }
    }

    /// Empties the rings and the counts.
    pub(crate) fn restart(&mut self) {
        self.write_position = 0;
        self.filled = 0;
        self.since_hop = 0;
        self.since_find = 0;
        self.reference.iter_mut().for_each(|sample| *sample = 0.0);
        self.measurement.iter_mut().for_each(|sample| *sample = 0.0);
    }

    /// Takes in one sample of each signal.
    #[inline]
    pub(crate) fn push(&mut self, reference: f64, measurement: f64) {
        self.reference[self.write_position] = reference;
        self.measurement[self.write_position] = measurement;
        self.write_position = (self.write_position + 1) & (RING - 1);
        self.filled = (self.filled + 1).min(RING);
        self.since_hop += 1;
        self.since_find += 1;
    }

    /// Gives the REFERENCE sample `back` samples before the newest.
    #[inline]
    pub(crate) fn reference(&self, back: usize) -> f64 {
        self.reference[self.index(back)]
    }

    /// Gives the MEASUREMENT sample `back` samples before the newest.
    #[inline]
    pub(crate) fn measurement(&self, back: usize) -> f64 {
        self.measurement[self.index(back)]
    }

    /// Where the sample `back` samples before the newest stands. Why: both rings are read by age.
    #[inline]
    fn index(&self, back: usize) -> usize {
        (self.write_position + RING - 1 - back) & (RING - 1)
    }
}
