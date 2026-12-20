// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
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
