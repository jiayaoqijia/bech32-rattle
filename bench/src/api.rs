// Copyright 2026 The bech32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that the benchmark times, written for this port. rust/src/api.rs has them for the Rust crate.

use bech32::{segwit, Hrp, Variant};

pub fn hrp() -> Option<Hrp> {
    match Hrp::parse("bc") {
        Ok(hrp) => Some(hrp),
        Err(_) => None,
    }
}

pub fn encode(hrp: &Hrp, data: &[u8]) -> usize {
    match bech32::encode(hrp, data, Variant::Bech32m) {
        Ok(text) => text.len(),
        Err(_) => 0,
    }
}

pub fn text(hrp: &Hrp, data: &[u8]) -> String {
    match bech32::encode(hrp, data, Variant::Bech32m) {
        Ok(text) => text,
        Err(_) => String::new(),
    }
}

pub fn decode(text: &str) -> usize {
    match bech32::decode(text) {
        Ok(x) => x.1.len(),
        Err(_) => 0,
    }
}

pub fn segwit_encode(hrp: &Hrp, program: &[u8]) -> usize {
    match segwit::encode(hrp, 0, program) {
        Ok(text) => text.len(),
        Err(_) => 0,
    }
}

pub fn segwit_text(hrp: &Hrp, program: &[u8]) -> String {
    match segwit::encode(hrp, 0, program) {
        Ok(text) => text,
        Err(_) => String::new(),
    }
}

pub fn segwit_decode(text: &str) -> usize {
    match segwit::decode(text) {
        Ok(x) => x.2.len(),
        Err(_) => 0,
    }
}
