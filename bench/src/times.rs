// Copyright 2026 The bech32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times encoding and decoding. This file also compiles against the Rust crate `bech32`, with which it compares,
// through rust/src/api.rs: see README.md.

use crate::api;
use std::hint::black_box;
use std::time::Instant;

fn random(len: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261223;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

// `len` is that of the bytes, also for decoding. `best` is the time of all rounds together.
fn report(name: &str, size: &str, best: u64, len: usize, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 1000 / best;
    println!("{:<16} {:<10} {:>9}.{} ns {:>5} MB/s", name, size, tenths / 10, tenths % 10, speed);
}

const RUNS: usize = 9;
const ROUNDS: usize = 200000;

pub fn all() {
    let hrp = match api::hrp() {
        Some(hrp) => hrp,
        None => return,
    };
    // A first round, not reported, so that the processor is up to speed for the first line.
    let data = random(100);
    let start = Instant::now();
    while start.elapsed().as_millis() < 500 {
        black_box(api::encode(&hrp, black_box(&data)));
    }
    for (size, len) in [("20 bytes", 20), ("32 bytes", 32)] {
        let program = random(len);
        let text = api::segwit_text(&hrp, &program);
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..ROUNDS {
                black_box(api::segwit_encode(&hrp, black_box(&program)));
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        report("segwit_encode", size, best, len, ROUNDS);
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..ROUNDS {
                black_box(api::segwit_decode(black_box(&text)));
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        report("segwit_decode", size, best, len, ROUNDS);
    }
    for (size, len) in [("5 bytes", 5), ("100 bytes", 100), ("600 bytes", 600)] {
        let data = random(len);
        let text = api::text(&hrp, &data);
        let rounds = ROUNDS * 20 / (len + 20);
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(api::encode(&hrp, black_box(&data)));
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        report("encode", size, best, len, rounds);
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(api::decode(black_box(&text)));
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        report("decode", size, best, len, rounds);
    }
}
