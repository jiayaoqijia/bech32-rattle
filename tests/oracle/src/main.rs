// Copyright 2026 The bech32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes test cases with the answers of the Rust crate `bech32` 0.12.0, one a line:
//
//     KIND ARG INPUT DATA|STATUS A OUT OUT2
//
// KIND is `h` (Hrp::parse of INPUT), `n` (encoded_length), `e` (encode), `l` (encode_lower), `u` (encode_upper),
// `d` (decode of INPUT), `s` (segwit::encode) or `w` (segwit::decode of INPUT). For the encoders INPUT is the HRP
// and DATA the bytes or the witness program; ARG is the variant (0 Bech32, 1 Bech32m) or the witness version.
// INPUT, DATA, OUT and OUT2 are hexadecimal, `-` for nothing. STATUS is 0 for `Ok`, else the number of the
// variant of the port's flat `Error` (1 MissingSeparator, 2 InvalidChar, .. 20 InvalidSegwitV0), and A is its
// value, 0 if it has none or if it is a residue, which the crate keeps private. OUT is the string, the HRP or
// the length, OUT2 the bytes, with the witness version first for `w`.

use bech32::primitives::decode::{
    CharError, ChecksumError, PaddingError, SegwitHrpstringError, UncheckedHrpstringError,
};
use bech32::primitives::hrp;
use bech32::primitives::iter::Fe32IterExt;
use bech32::primitives::segwit::WitnessLengthError;
use bech32::{segwit, Bech32, Bech32m, Fe32, Hrp};
use std::fmt::Write as _;
use std::io::Write as _;

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for b in bytes {
        write!(s, "{:02x}", b).unwrap();
    }
    s
}

fn of_hrp(e: &hrp::Error) -> (usize, usize) {
    match *e {
        hrp::Error::Empty => (4, 0),
        hrp::Error::TooLong(n) => (5, n),
        hrp::Error::NonAsciiChar(c) => (6, c as usize),
        hrp::Error::InvalidAsciiByte(b) => (7, b as usize),
        hrp::Error::MixedCase => (8, 0),
        _ => (98, 0),
    }
}

fn of_unchecked(e: &UncheckedHrpstringError) -> (usize, usize) {
    match e {
        UncheckedHrpstringError::Char(c) => match *c {
            CharError::MissingSeparator => (1, 0),
            CharError::NothingAfterSeparator => (99, 0),
            CharError::InvalidChar(c) => (2, c as usize),
            CharError::MixedCase => (3, 0),
            _ => (98, 0),
        },
        UncheckedHrpstringError::Hrp(h) => of_hrp(h),
        _ => (98, 0),
    }
}

fn of_checksum(e: &ChecksumError) -> (usize, usize) {
    match e {
        ChecksumError::CodeLength(c) => (9, c.encoded_length),
        ChecksumError::InvalidResidue(_) => (11, 0),
        ChecksumError::InvalidLength => (10, 0),
        _ => (98, 0),
    }
}

fn of_segwit(e: &SegwitHrpstringError) -> (usize, usize) {
    match e {
        SegwitHrpstringError::Unchecked(u) => of_unchecked(u),
        SegwitHrpstringError::NoData => (14, 0),
        SegwitHrpstringError::TooLong(n) => (13, *n),
        SegwitHrpstringError::InvalidWitnessVersion(v) => (15, v.to_u8() as usize),
        SegwitHrpstringError::Padding(p) => match p {
            PaddingError::TooMuch => (16, 0),
            PaddingError::NonZero => (17, 0),
            _ => (98, 0),
        },
        SegwitHrpstringError::WitnessLength(w) => of_length(w),
        SegwitHrpstringError::Checksum(c) => of_checksum(c),
        _ => (98, 0),
    }
}

fn of_length(w: &WitnessLengthError) -> (usize, usize) {
    match w {
        WitnessLengthError::TooShort => (18, 0),
        WitnessLengthError::TooLong => (19, 0),
        WitnessLengthError::InvalidSegwitV0 => (20, 0),
        _ => (98, 0),
    }
}

fn of_encode(e: &bech32::EncodeError) -> (usize, usize) {
    match e {
        bech32::EncodeError::TooLong(c) => (12, c.encoded_length),
        _ => (98, 0),
    }
}

fn of_segwit_encode(e: &segwit::EncodeError) -> (usize, usize) {
    match e {
        segwit::EncodeError::WitnessVersion(v) => (15, v.0.to_u8() as usize),
        segwit::EncodeError::WitnessLength(w) => of_length(w),
        segwit::EncodeError::TooLong(n) => (13, n.0),
        _ => (98, 0),
    }
}

fn line((st, a): (usize, usize), out: &[u8], out2: &[u8]) -> String {
    format!("{} {} {} {}", st, a, hex(out), hex(out2))
}

fn answer(kind: u8, arg: usize, input: &[u8], data: &[u8]) -> String {
    let text = std::str::from_utf8(input).unwrap();
    match kind {
        b'h' => match Hrp::parse(text) {
            Ok(h) => line((0, 0), h.as_bytes(), &[]),
            Err(e) => line(of_hrp(&e), &[], &[]),
        },
        b'n' | b'e' | b'l' | b'u' => {
            let h = Hrp::parse(text).unwrap();
            let r = match (kind, arg) {
                (b'n', 0) => match bech32::encoded_length::<Bech32>(h, data) {
                    Ok(n) => return line((0, n), &[], &[]),
                    Err(c) => return line((12, c.encoded_length), &[], &[]),
                },
                (b'n', _) => match bech32::encoded_length::<Bech32m>(h, data) {
                    Ok(n) => return line((0, n), &[], &[]),
                    Err(c) => return line((12, c.encoded_length), &[], &[]),
                },
                (b'e', 0) => bech32::encode::<Bech32>(h, data),
                (b'e', _) => bech32::encode::<Bech32m>(h, data),
                (b'l', 0) => bech32::encode_lower::<Bech32>(h, data),
                (b'l', _) => bech32::encode_lower::<Bech32m>(h, data),
                (_, 0) => bech32::encode_upper::<Bech32>(h, data),
                (_, _) => bech32::encode_upper::<Bech32m>(h, data),
            };
            match r {
                Ok(s) => line((0, 0), s.as_bytes(), &[]),
                Err(e) => line(of_encode(&e), &[], &[]),
            }
        }
        b'd' => match bech32::decode(text) {
            Ok((h, bytes)) => line((0, 0), h.as_bytes(), &bytes),
            Err(bech32::DecodeError::Parse(u)) => line(of_unchecked(&u), &[], &[]),
            Err(bech32::DecodeError::Checksum(c)) => line(of_checksum(&c), &[], &[]),
            Err(_) => line((98, 0), &[], &[]),
        },
        b's' => {
            let h = Hrp::parse(text).unwrap();
            let v = Fe32::try_from(arg as u8).unwrap();
            match segwit::encode(h, v, data) {
                Ok(s) => line((0, 0), s.as_bytes(), &[]),
                Err(e) => line(of_segwit_encode(&e), &[], &[]),
            }
        }
        _ => match segwit::decode(text) {
            Ok((h, v, bytes)) => {
                let mut all = vec![v.to_u8()];
                all.extend_from_slice(&bytes);
                line((0, 0), h.as_bytes(), &all)
            }
            Err(e) => line(of_segwit(&e.0), &[], &[]),
        },
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.below(256) as u8).collect()
    }
}

const CHARSET: &[u8] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

// Texts near `text`: one character changed, case flipped, one more or one less, a separator added.
fn near(rng: &mut Rng, text: &[u8]) -> Vec<Vec<u8>> {
    let odd: &[u8] = b"1bio!~ \x7f\x00BIO=";
    let mut all = vec![text.to_vec(), text.to_ascii_uppercase()];
    for _ in 0..4 {
        if text.is_empty() {
            break;
        }
        let i = rng.below(text.len() as u64) as usize;
        let mut t = text.to_vec();
        t[i] = CHARSET[rng.below(32) as usize];
        all.push(t);
        let mut t = text.to_vec();
        t[i] = odd[rng.below(odd.len() as u64) as usize];
        all.push(t);
        let mut t = text.to_vec();
        t[i] = t[i].to_ascii_uppercase();
        all.push(t);
        let mut t = text.to_vec();
        t.remove(i);
        all.push(t);
        let mut t = text.to_vec();
        t.insert(i, CHARSET[rng.below(32) as usize]);
        all.push(t);
    }
    let mut t = text.to_vec();
    t.push(CHARSET[rng.below(32) as usize]);
    all.push(t);
    all
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut rng = Rng(0x5eed_b3c2);
    let mut count = 0usize;
    let mut case = |out: &mut std::io::BufWriter<std::fs::File>, kind: u8, arg: usize, input: &[u8], data: &[u8]| {
        writeln!(out, "{} {} {} {}|{}", kind as char, arg, hex(input), hex(data), answer(kind, arg, input, data))
            .unwrap();
        count += 1;
    };
    let long: Vec<u8> = vec![b'x'; 83];
    let longer: Vec<u8> = vec![b'x'; 84];
    let mut hrps: Vec<Vec<u8>> = vec![
        b"bc".to_vec(), b"tb".to_vec(), b"bcrt".to_vec(), b"a".to_vec(), b"A".to_vec(), b"BC".to_vec(),
        b"!~".to_vec(), b"1".to_vec(), b"an83".to_vec(), long.clone(),
    ];
    // Hrp::parse, of chosen and random texts.
    for h in [b"".to_vec(), longer.clone(), b"aB".to_vec(), b"a b".to_vec(), b"\x7f".to_vec(), b"\x00".to_vec()] {
        case(&mut out, b'h', 0, &h, &[]);
    }
    for h in &hrps {
        case(&mut out, b'h', 0, h, &[]);
    }
    for _ in 0..3000 {
        let n = rng.below(90) as usize;
        let h: Vec<u8> = (0..n).map(|_| if rng.below(4) == 0 { rng.below(128) as u8 } else { 33 + rng.below(94) as u8 }).collect();
        case(&mut out, b'h', 0, &h, &[]);
        if hrps.len() < 40 && Hrp::parse(std::str::from_utf8(&h).unwrap()).is_ok() {
            hrps.push(h);
        }
    }
    // The encoders, and decode of what they wrote and of texts near it.
    for h in hrps.clone() {
        for round in 0..60 {
            let n = if round < 50 { rng.below(70) as usize } else { 560 + rng.below(120) as usize };
            let data = rng.bytes(n);
            for variant in 0..2 {
                for kind in [b'n', b'e', b'l', b'u'] {
                    case(&mut out, kind, variant, &h, &data);
                }
                let text = match variant {
                    0 => bech32::encode::<Bech32>(Hrp::parse(std::str::from_utf8(&h).unwrap()).unwrap(), &data),
                    _ => bech32::encode::<Bech32m>(Hrp::parse(std::str::from_utf8(&h).unwrap()).unwrap(), &data),
                };
                if let Ok(text) = text {
                    for t in near(&mut rng, text.as_bytes()) {
                        case(&mut out, b'd', 0, &t, &[]);
                    }
                }
            }
        }
    }
    // segwit::encode, and segwit::decode of what it wrote and of texts near it.
    for h in hrps.clone() {
        for version in 0..32usize {
            for n in [0usize, 1, 2, 19, 20, 21, 31, 32, 33, 39, 40, 41] {
                let data = rng.bytes(n);
                case(&mut out, b's', version, &h, &data);
                let hrp = Hrp::parse(std::str::from_utf8(&h).unwrap()).unwrap();
                if let Ok(text) = segwit::encode(hrp, Fe32::try_from(version as u8).unwrap(), &data) {
                    for t in near(&mut rng, text.as_bytes()) {
                        case(&mut out, b'w', 0, &t, &[]);
                        case(&mut out, b'd', 0, &t, &[]);
                    }
                }
            }
        }
    }
    // Strings built from symbols with every length of data part, so that padding and residues vary.
    for _ in 0..4000 {
        let h = &hrps[rng.below(hrps.len() as u64) as usize];
        let n = rng.below(100) as usize;
        let mut t = h.clone();
        t.push(b'1');
        for _ in 0..n {
            t.push(CHARSET[rng.below(32) as usize]);
        }
        case(&mut out, b'w', 0, &t, &[]);
        case(&mut out, b'd', 0, &t, &[]);
    }
    // Strings with a valid checksum over any symbols, so that the witness version, padding and length vary.
    for _ in 0..6000 {
        let h = &hrps[rng.below(hrps.len() as u64) as usize];
        let hrp = Hrp::parse(std::str::from_utf8(h).unwrap()).unwrap();
        let n = rng.below(70) as usize;
        let mut fes: Vec<Fe32> = (0..n).map(|_| Fe32::try_from(rng.below(32) as u8).unwrap()).collect();
        if n > 0 && rng.below(2) == 0 {
            fes[0] = Fe32::try_from(rng.below(17) as u8).unwrap();
        }
        let m = rng.below(2) == 0;
        let text: String = if m {
            fes.iter().copied().with_checksum::<Bech32m>(&hrp).chars().collect()
        } else {
            fes.iter().copied().with_checksum::<Bech32>(&hrp).chars().collect()
        };
        case(&mut out, b'w', 0, text.as_bytes(), &[]);
        case(&mut out, b'd', 0, text.as_bytes(), &[]);
    }
    // Random ASCII.
    for _ in 0..3000 {
        let n = rng.below(40) as usize;
        let t: Vec<u8> = (0..n)
            .map(|_| match rng.below(6) {
                0 => rng.below(128) as u8,
                1 => b'1',
                _ => CHARSET[rng.below(32) as usize],
            })
            .collect();
        case(&mut out, b'w', 0, &t, &[]);
        case(&mut out, b'd', 0, &t, &[]);
    }
    // Long strings, past 90 and past 1023.
    for n in [85usize, 86, 87, 88, 1015, 1016, 1017, 1018, 1019, 1020, 1030] {
        let mut t = b"bc1".to_vec();
        for i in 0..n {
            t.push(CHARSET[i % 32]);
        }
        case(&mut out, b'w', 0, &t, &[]);
        case(&mut out, b'd', 0, &t, &[]);
    }
    drop(case);
    out.flush().unwrap();
    eprintln!("oracle: {} cases", count);
}
