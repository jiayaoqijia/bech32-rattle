// Copyright 2026 The bech32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use bech32::{segwit, Error, Hrp, Variant};

// The number at `from`, and where the next field starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'|' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

// The bytes written in hexadecimal at `from`, and where the next field starts.
fn bytes(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut i = from;
    if i < data.len() && data[i] == b'-' {
        return (out, i + 2);
    }
    while i + 1 < data.len() && data[i] != b' ' && data[i] != b'|' && data[i] != b'\n' {
        out.push(digit(data[i]) * 16 + digit(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

fn hex(bytes: &[u8]) -> Vec<u8> {
    let digits = b"0123456789abcdef";
    let mut out = Vec::new();
    if bytes.is_empty() {
        out.push(b'-');
    }
    for &b in bytes {
        out.push(digits[(b / 16) as usize]);
        out.push(digits[(b % 16) as usize]);
    }
    out
}

fn status(e: &Error) -> (usize, usize) {
    match *e {
        Error::MissingSeparator => (1, 0),
        Error::InvalidChar(c) => (2, c as usize),
        Error::MixedCase => (3, 0),
        Error::HrpEmpty => (4, 0),
        Error::HrpTooLong(n) => (5, n),
        Error::HrpNonAscii(c) => (6, c as usize),
        Error::HrpInvalidByte(c) => (7, c as usize),
        Error::HrpMixedCase => (8, 0),
        Error::CodeLength(n) => (9, n),
        Error::ChecksumLength => (10, 0),
        Error::InvalidResidue(_) => (11, 0),
        Error::TooLong(n) => (12, n),
        Error::SegwitTooLong(n) => (13, n),
        Error::NoData => (14, 0),
        Error::InvalidWitnessVersion(v) => (15, v as usize),
        Error::PaddingTooMuch => (16, 0),
        Error::PaddingNonZero => (17, 0),
        Error::WitnessTooShort => (18, 0),
        Error::WitnessTooLong => (19, 0),
        Error::InvalidSegwitV0 => (20, 0),
    }
}

fn line(st: (usize, usize), out: &[u8], out2: &[u8]) -> Vec<u8> {
    let mut line = format!("{} {} ", st.0, st.1).into_bytes();
    line.extend_from_slice(&hex(out));
    line.push(b' ');
    line.extend_from_slice(&hex(out2));
    line
}

fn of_string(r: Result<String, Error>) -> Vec<u8> {
    match r {
        Ok(s) => line((0, 0), s.as_bytes(), &[]),
        Err(e) => line(status(&e), &[], &[]),
    }
}

fn answer(kind: u8, arg: usize, input: &[u8], data: &[u8]) -> Vec<u8> {
    let text = match std::str::from_utf8(input) {
        Ok(text) => text,
        Err(_) => "",
    };
    let variant = if arg == 0 { Variant::Bech32 } else { Variant::Bech32m };
    if kind == b'h' {
        return match Hrp::parse(text) {
            Ok(h) => line((0, 0), h.as_bytes(), &[]),
            Err(e) => line(status(&e), &[], &[]),
        };
    }
    if kind == b'd' {
        return match bech32::decode(text) {
            Ok(x) => line((0, 0), x.0.as_bytes(), &x.1),
            Err(e) => line(status(&e), &[], &[]),
        };
    }
    if kind == b'w' {
        return match segwit::decode(text) {
            Ok(x) => {
                let mut all = Vec::new();
                all.push(x.1);
                all.extend_from_slice(&x.2);
                line((0, 0), x.0.as_bytes(), &all)
            }
            Err(e) => line(status(&e), &[], &[]),
        };
    }
    let hrp = match Hrp::parse(text) {
        Ok(h) => h,
        Err(_) => return Vec::new(),
    };
    if kind == b'n' {
        return match bech32::encoded_length(&hrp, data) {
            Ok(n) => line((0, n), &[], &[]),
            Err(e) => line(status(&e), &[], &[]),
        };
    }
    if kind == b'e' {
        return of_string(bech32::encode(&hrp, data, variant));
    }
    if kind == b'l' {
        return of_string(bech32::encode_lower(&hrp, data, variant));
    }
    if kind == b'u' {
        return of_string(bech32::encode_upper(&hrp, data, variant));
    }
    if arg > 255 {
        return Vec::new();
    }
    of_string(segwit::encode(&hrp, arg as u8, data))
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (arg, next) = number(&data, from + 2);
        let (input, next) = bytes(&data, next);
        let (data_bytes, begin) = bytes(&data, next);
        let mut end = begin;
        while end < data.len() && data[end] != b'\n' {
            end += 1;
        }
        let got = answer(kind, arg, &input, &data_bytes);
        if got.as_slice() == &data[begin..end] {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: the case at byte {}", from);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
