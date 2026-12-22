# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `bech32`

Copyright (c) 2017 Clark Moody, and the authors of
[rust-bitcoin/rust-bech32](https://github.com/rust-bitcoin/rust-bech32), under the [MIT](licenses/bech32/LICENSE-MIT)
license.

| Files | Follow |
|:--|:--|
| `bech32/src/lib.rt` | The interface of version 0.12.0: `Hrp` and `Hrp::parse`, `encode`, `encode_lower`, `encode_upper`, `encoded_length` and `decode`, the errors and their messages, and the order in which strings are checked |
| `bech32/src/segwit.rt` | `segwit::encode`, `encode_v0`, `encode_v1` and `decode`, with the checks of witness versions, lengths and padding |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Proofs and files from other ports

The shape of `tests/vector_test`, `bench`, `example` and the documents, the planted bugs, and the way the proofs treat
a slice and a loop over indices are adapted from [base32-rattle](https://github.com/jiayaoqijia/base32-rattle), which
took them from [hex-rattle](https://github.com/jiayaoqijia/hex-rattle) and
[base16ct-rattle](https://github.com/jiayaoqijia/base16ct-rattle). They are under the same license and have the same
authors. The checksum of Bech32 is a code over 32 symbols, not a CRC of bits, so the proofs of
[crc-rattle](https://github.com/jiayaoqijia/crc-rattle) didn't apply. Its laws of `xor` come from AnTT's library.

## The definition

`bech32/specs/Lib.antt` follows [BIP 173](https://github.com/bitcoin/bips/blob/master/bip-0173.mediawiki) by Pieter
Wuille and Greg Maxwell, and [BIP 350](https://github.com/bitcoin/bips/blob/master/bip-0350.mediawiki) by Pieter
Wuille: the alphabet, the generators of the checksum, the expansion of the HRP and the two constants. It copies no
text from there. Some of their test vectors are in `bech32/proofs/Examples.antt` and `example`.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
