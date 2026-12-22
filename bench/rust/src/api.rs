// Copyright 2026 The bech32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that the benchmark times, written for the Rust crate `bech32` 0.12.0.

use bech32::{segwit, Bech32m, Fe32, Hrp};

pub fn hrp() -> Option<Hrp> {
    Hrp::parse("bc").ok()
}

pub fn encode(hrp: &Hrp, data: &[u8]) -> usize {
    bech32::encode::<Bech32m>(*hrp, data).map(|t| t.len()).unwrap_or(0)
}

pub fn text(hrp: &Hrp, data: &[u8]) -> String {
    bech32::encode::<Bech32m>(*hrp, data).unwrap_or_default()
}

pub fn decode(text: &str) -> usize {
    bech32::decode(text).map(|x| x.1.len()).unwrap_or(0)
}

pub fn segwit_encode(hrp: &Hrp, program: &[u8]) -> usize {
    segwit::encode(*hrp, Fe32::Q, program).map(|t| t.len()).unwrap_or(0)
}

pub fn segwit_text(hrp: &Hrp, program: &[u8]) -> String {
    segwit::encode(*hrp, Fe32::Q, program).unwrap_or_default()
}

pub fn segwit_decode(text: &str) -> usize {
    segwit::decode(text).map(|x| x.2.len()).unwrap_or(0)
}
