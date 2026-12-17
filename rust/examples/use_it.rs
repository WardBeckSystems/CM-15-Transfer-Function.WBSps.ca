// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Measures a path that delays by 10 ms, with the CM-15. Run: cargo run --example use_it
use wbs_transfer_function::{CM15, POINT_1K};

fn main() {
    let mut s = 1u32; // white noise as the source
    let source: Vec<f32> = (0..240_000).map(|_| { s ^= s << 13; s ^= s >> 17; s ^= s << 5; (s as f32 / u32::MAX as f32 - 0.5) * 0.2 }).collect();
    let mut path = [vec![0.0; 480], source[..source.len() - 480].to_vec()].concat(); // 480 samples late
    let mut tf = CM15::new();
    for (out, into) in path.chunks_mut(256).zip(source.chunks(256)) {
        tf.process_keyed(48_000, &mut [out], &[into]); // MEASUREMENT, then the KEY: the REFERENCE
    }
    let (db, _phase, coherence) = tf.at(POINT_1K);
    println!("delay {:.1} samples, 1 kHz {:.1} dB, coherence {:.2}", tf.delay_samples().unwrap(), db.unwrap(), coherence.unwrap());
    assert!((tf.delay_samples().unwrap() - 480.0).abs() < 0.5);
}
