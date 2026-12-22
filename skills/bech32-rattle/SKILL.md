---
name: bech32-rattle
description: "Use bech32-rattle, proved Bech32 and Bech32m (BIP 173 and BIP 350) for Rattle, with the interface of the Rust crate `bech32`: human-readable parts, checksums, and segwit addresses of every witness version. Use when Rattle code (.rt files) writes or reads Bech32 strings or Bitcoin segwit addresses, when porting Rust code that uses the `bech32` crate, or when a proof has to say what such a string stands for, or that decoding what was encoded gives it back."
license: GPL-3.0-only
---

# bech32-rattle

Bech32 and Bech32m strings, as the Rust crate `bech32` 0.12.0 writes and reads them: a human-readable part (HRP), the
separator `1`, the data in symbols of five bits, and a checksum of six symbols. Its contracts are proved, and so is
the round trip, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bech32-rattle`. If there is none, clone `https://github.com/jiayaoqijia/bech32-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bech32_rattle")
   local_path_override(module_name = "bech32_rattle", path = "../bech32-rattle")
   ```

3. Add `"@bech32_rattle//bech32"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use bech32::{segwit, Error, Hrp, Variant};

let hrp = match Hrp::parse("bc") { Ok(h) => h, Err(_) => return };
let text = bech32::encode(&hrp, b"hello", Variant::Bech32m);       // Ok of a lower-case string
let upper = bech32::encode_upper(&hrp, b"hello", Variant::Bech32);  // the same in upper case, with Bech32
let back = bech32::decode("bc1...");                                // Ok((hrp, bytes)), either checksum
let address = segwit::encode(&hrp, 0, &program);                    // version 0 has Bech32, later ones Bech32m
let parts = segwit::decode("bc1q...");                              // Ok((hrp, version, program))
```

- **`Variant`** is `Bech32` or `Bech32m`, an argument where the crate has a type parameter.
- **The witness version is a `u8`** from 0 to 16, where the crate has `Fe32`.
- **`Error`** is one flat enum where the crate has a tree: `MissingSeparator`, `InvalidChar(u8)`, `MixedCase`,
  `HrpEmpty`, `HrpTooLong(usize)`, `HrpNonAscii(u8)`, `HrpInvalidByte(u8)`, `HrpMixedCase`, `CodeLength(usize)`,
  `ChecksumLength`, `InvalidResidue(u32)`, `TooLong(usize)`, `SegwitTooLong(usize)`, `NoData`,
  `InvalidWitnessVersion(u8)`, `PaddingTooMuch`, `PaddingNonZero`, `WitnessTooShort`, `WitnessTooLong` and
  `InvalidSegwitV0`. A character that isn't ASCII is reported as its first byte.
- **`decode` doesn't check the padding**, as in the crate; `segwit::decode` does.

## Prove with it

`Rattle.bech32.specs` has the definitions, on lists of bytes. An `Hrp` is seen as `take hrp.now.size hrp.now.buf`.

| Word | Meaning |
|:--|:--|
| `parse_at s n` | `Ok` of the HRP of the first `n` characters of `s`, or `Err` of the error |
| `encode upper variant h bytes` | The string, or `TooLong` |
| `write upper variant h symbols` | The string of an HRP and symbols of five bits, with the checksum |
| `fes bytes` | The symbols of the bytes |
| `decode s` | `Ok` of the HRP and the bytes, or `Err` of the error |
| `segwit_encode h v program`, `segwit_decode s` | The same for addresses |

`bech32::decode(s)` gives `elim result [ Ok x ↦ decode s.now ≡ Ok (take x.0.size x.0.buf, x.1) | Err e ↦ decode
s.now ≡ Err e ]`, and the others are alike.

`Rattle.bech32.specs.RoundTrip` has the laws for callers:

- `decode-encode u v text h l e`: if `parse_at text (length text) ≡ Ok h` (what `Hrp::parse` promises), every byte of
  `l` is below 256, and `encode u v h l ≡ Ok e`, then `decode e ≡ Ok (gen (hrp_char u h) (length h), l)`: the HRP in
  the case in which it was written, and the same bytes.
- `segwit-decode-encode text h l e v`: the same for `segwit_encode` and `segwit_decode`, which give back the version
  and the program too.
- `residue-written`: every string that `write` makes has the residue of its variant.

`Rattle.bech32.specs.Lemmas` has `checksum-residue`, the reason for that, and `byte-back`, which reads a byte back
from its symbols.

## Don't

- Don't expect the crate's error types: match on the flat `Error`.
- Don't take the time of a call as independent of the data. It isn't proved, and the code branches on the characters.
- Don't read the checksum's error as a correction: the port, like `decode` in the crate, only says that it is wrong.
