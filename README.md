<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bech32-rattle</h1>

<p align="center">
  <strong>Bech32, Bech32m and segwit addresses, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-bitcoin/rust-bech32"><code>bech32</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/round%20trip-proved-brightgreen" alt="round trip: proved" />
  <img src="https://img.shields.io/badge/unsafe-1%20call%2C%20proved-brightgreen" alt="unsafe: 1 call, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bech32%200.12.0-427%2C918%20cases-blue" alt="tested against bech32 0.12.0: 427,918 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-bitcoin/rust-bech32"><img src="https://img.shields.io/badge/port%20of-bech32-dea584?logo=rust&amp;logoColor=white" alt="port of: bech32" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Only tested, not proved:** that it gives the same results as the Rust crate, in 427,918 cases. **Neither proved
> nor tested:** the messages of the errors, and that the time of a call doesn't depend on the data. The tests use
> ASCII strings only.

Bech32 writes data as a human-readable part, the separator `1`, and characters of 32 that survive being read aloud or
typed by hand, followed by a checksum that catches up to four wrong characters. Bitcoin's segwit addresses are written
in it, and so are Lightning invoices and the addresses of many other chains. The Rust crate `bech32` has the two
checksums of BIP 173 and BIP 350, and segwit addresses of every version. This port has the same functions. It is
proved that each gives exactly the string, the bytes or the error that a short definition says, for every input, and
that decoding what was encoded gives it back.

```rust
use bech32::{segwit, Error, Hrp, Variant};

let bc = Hrp::parse("bc")?;
let text = bech32::encode(&bc, b"hello", Variant::Bech32m)?;
assert!(bech32::decode(&text)?.1 == b"hello".to_vec());

let (hrp, version, program) = segwit::decode("BC1QW508D6QEJXTDG4Y5R3ZARVARY0C5XW7KV8F3T4")?;
assert!(version == 0 && program.len() == 20);
assert!(segwit::decode("bc1qw508d6qejxtdg4y5r3zarvaRy0c5xw7kv8f3t4") == Err(Error::MixedCase));
```

| Claim | Basis |
|:--|:--|
| Each function gives exactly the string, the HRP, the bytes or the error of the definition, and reads or writes no memory that it shouldn't | **Proved**, for every input |
| Decoding a string that was encoded gives back its HRP and bytes, and a segwit address its version and program | **Proved** |
| The checksum of every written string brings the residue to the constant of its variant | **Proved** |
| Strings and addresses of the test vectors of BIP 173 and BIP 350, valid and refused | **Proved**, computed from the definition |
| It gives the same results as the Rust crate, also each error with its value, in 427,918 cases | **Tested** |
| The messages of the errors, and the time of a call | Neither proved nor tested |
| Encoding is 1.3 to 1.9 times slower than the Rust crate, and decoding 8 % to 16 % faster | **Measured**, on one machine |

## Features

- **Proved from the definition**, for strings of every length and every HRP, in both cases.
- **Both checksums**: Bech32 (BIP 173) and Bech32m (BIP 350), chosen by `Variant`. `decode` takes either, as the crate
  does.
- **Segwit addresses**: versions 0 to 16, programs of 2 to 40 bytes, version 0 with Bech32 and the others with
  Bech32m, and the checks of BIP 350 on the padding.
- **Exact errors**: the character, the length, the residue, the version, and which rule of the HRP or the program was
  broken, in the crate's order.
- **The round trip is proved**, so a proof of yours that encodes and decodes needs no reasoning about checksums.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be
done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/bech32-rattle.git
cd bech32-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# Compare the speed with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about 25 minutes here. This library's
own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bech32_rattle")
local_path_override(module_name = "bech32_rattle", path = "../bech32-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bech32_rattle//bech32",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the core of the
definition that the contracts rest on, from [`bech32/specs/Lib.antt`](bech32/specs/Lib.antt). Strings are lists of
bytes:

```
step r v = the polymod step of BIP 173: r times x plus v, less the generators that the top five bits of r ask for
pm f r i n = the residue after the symbols f i, …, f (i + n - 1)
hrp_res h = the residue of the high bits of each character of h, a 0, and the low bits, from 1

write upper variant h symbols =
    the HRP in that case ++ [ '1' ] ++ the character of each symbol
      ++ the six symbols of (pm of six zeros after h and the symbols) xor (1 for Bech32, 0x2bc830a3 for Bech32m)

decode s = from the end, the last '1', each character after it with a symbol, and one case (chk);
           the HRP (parse_at); at most 1023 characters; six symbols of checksum; a residue of 1 or 0x2bc830a3;
           then the bytes of the symbols, dropping the bits past the last byte
```

The full text, in AnTT, is 177 lines. The segwit part adds the version, the lengths, the checksum of each version, and
the padding.

```mermaid
flowchart LR
    src["<b>bech32/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bech32/specs</b><br/>what a string stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bech32/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `Hrp::parse` | `parse_at` of the text: the HRP, or `HrpEmpty`, `HrpTooLong`, `HrpNonAscii`, `HrpInvalidByte` or `HrpMixedCase` |
| `Hrp::len`, `Hrp::as_bytes` | Its size, and its characters as parsed |
| `encoded_length` | `encoded_length` of the HRP and the length, or `TooLong` past 1023 |
| `encode`, `encode_lower`, `encode_upper` | `encode` in lower or upper case: `write` of the HRP and the symbols of the bytes, or `TooLong` |
| `decode` | `decode` of the string |
| `segwit::encode`, `encode_v0`, `encode_v1` | `segwit_encode` of the HRP, the version and the program |
| `segwit::decode` | `segwit_decode` of the string |

Nothing panics, and every call ends. [`bech32/specs/RoundTrip.antt`](bech32/specs/RoundTrip.antt) has the laws for
callers:

| Lemma | Says |
|:--|:--|
| `decode-encode` | What `encode`, `encode_lower` or `encode_upper` writes for an HRP that `Hrp::parse` took decodes to that HRP, in the case in which it was written, and the same bytes |
| `segwit-decode-encode` | What `segwit::encode` writes decodes to its HRP in lower case, its version and its program |
| `residue-written` | The residue of every written string is the constant of its variant |
| `chk-written`, `parse-written` | The separator of a written string is found where it was written, and its HRP is taken |

[`bech32/specs/Lemmas.antt`](bech32/specs/Lemmas.antt) has the steps: `checksum-residue` (the six symbols of a checksum
bring any residue to the target) and `byte-back` (a byte comes back from the three symbols around it).
[`bech32/proofs/Examples.antt`](bech32/proofs/Examples.antt) has strings and addresses of BIP 173 and BIP 350, all
computed from the definition. [`example`](example) has a function that moves an address to another HRP, with a
contract that the default tactic proves alone.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`bech32/src`](bech32/src), and the definition above. The examples of
  the BIPs and the round trip are checks on the definition.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The time that a call takes depends on the data. A program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts | Definition, and laws for callers with their proofs | Proofs of the code |
|--:|--:|--:|--:|
| 449 | 68 | 721 | 747 |

The code was the easy part, and so were its contracts: each loop follows a list that the definition builds a step at a
time. The round trip took most of the proofs. The checksum needed one fact about `xor`, that a step adds a symbol in
the same way whatever came before. The bytes needed five cases of arithmetic, one for each place of a byte in a group
of five.

## Design

**Writing.** `write` copies the HRP in the case asked for, then `1`, then the character of each symbol, then the six
of the checksum. The symbols of the bytes are computed with `/` and `%` by powers of two: symbol `k` is bits `5 k` to
`5 k + 4`, from the two bytes around them. The residue is computed as BIP 173 says, a step for each symbol, with the
shifts and masks of the crate written as arithmetic.

**Reading.** `decode` looks at the characters from the end, as the crate does: the last `1` is the separator, each
character after it needs a symbol, and the string may not mix the cases. Then the HRP is checked, the length, and the
residue. The bytes are read from the symbols, three at a time.

```mermaid
flowchart LR
    s["a string"] --> chk["<b>from the end</b><br/>separator, symbols, case"]
    chk -- "MissingSeparator<br/>InvalidChar, MixedCase" --> err["an error"]
    chk --> hrp["<b>the HRP</b>"]
    hrp -- "HrpEmpty, HrpTooLong<br/>HrpInvalidByte …" --> err
    hrp --> res{"<b>length and residue</b>"}
    res -- "CodeLength, ChecksumLength<br/>InvalidResidue" --> err
    res --> ok["the HRP and the bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class chk,hrp step
    class ok done
    class err bad
```

The port has a flat `Error` where the crate has a tree of error types, an argument `Variant` where the crate has a type
parameter for the checksum, and a `u8` for the witness version where the crate has `Fe32`. An `Hrp` keeps its 83
bytes and its size, as in the crate.

## API

| Part | Available |
|:--|:--|
| `Hrp` | `parse`, `len`, `as_bytes`, with `Clone`, `Copy`, `Debug` |
| `Variant` | `Bech32`, `Bech32m` |
| Writing | `encoded_length`, `encode`, `encode_lower`, `encode_upper` |
| Reading | `decode` |
| `segwit` | `encode`, `encode_v0`, `encode_v1`, `decode`, `VERSION_0`, `VERSION_1`, `MAX_STRING_LENGTH` |
| `Error` | One variant for each error of the crate, with `Clone`, `Copy`, `Debug`, `Display`, `PartialEq`, `Eq`, `std::error::Error` |

### What is missing

- The crate's `primitives`: `Fe32` and the fields, the iterators that turn bytes into symbols, `CheckedHrpstring` and
  `SegwitHrpstring`, the error correction, and the `Checksum` trait for codes of your own.
- The writers to `fmt::Write` and `io::Write`, the constants `hrp::BC`, `TB` and `BCRT`, and a `no_std` build.
- Comparing two `Hrp` without regard to case. `as_bytes` gives the characters as parsed.

## Use it with an AI model

[`skills/bech32-rattle`](skills/bech32-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bech32-rattle
/plugin install bech32-rattle@bech32-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bech32-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a segwit address, check that it is for the main network and of version 1, and prove that writing its program
> back gives the same address.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bech32/src`](bech32/src) | The code, with its contracts |
| [`bech32/specs`](bech32/specs) | The definition of the string, and the laws for callers with their proofs |
| [`bech32/proofs`](bech32/proofs) | The proofs of the code, and the examples of the BIPs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 427,918 cases, and compares each with what the Rust crate 0.12.0 gave: the status, the
error with its value, the string, the HRP, the version and the bytes. The residue of `InvalidResidue` is left out,
since the crate keeps it private. `Hrp::parse` gets 16 chosen texts and 3,000 random ones. The four encoders get
ten HRPs, among them one of 83 characters, with 60 byte strings each in both variants, ten of them long enough to pass
1023 characters. Each string is decoded, also in upper case and with a character changed, raised, dropped or added.
Segwit addresses come for versions 0 to 31 and programs of 0 to 41 bytes, with the same changes. There are also 6,000
strings with a valid checksum over random symbols, which reach the checks of padding and versions, 7,000 random strings
of the alphabet and of other ASCII, and strings at the limits of 90 and 1023 characters. Every error but `HrpNonAscii`
comes up, since the cases are ASCII. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>Sixteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `Hrp::parse` keeps the HRP in lower case
- `encoded_length` forgets the separator
- `encoded_length` refuses 1023 characters
- `encode_lower` writes upper case
- `encode` calls `encode_upper`
- `write` puts `0` for the separator
- the step of the checksum has a wrong last generator
- the symbols of the bytes are shifted one bit too few
- the separator is the first `1` from the end, also in the HRP
- `decode` takes 2 as the residue of Bech32
- `decode` takes a checksum of five characters
- `decode` takes the wrong bits for a byte
- `segwit::encode` swaps the two checksums
- `segwit::decode` allows five bits of padding
- `segwit::decode` wants Bech32 for version 1
- version 0 takes a program of 31 bytes

Each time the build stopped with a goal that was open or false for some value, and made no executable. Bugs that the
build refused only because a proof no longer fit the code aren't counted.

</details>

## Benchmarks

One call, and the lower the better. The length is that of the bytes, with the HRP `bc`, Bech32m for `encode`, and
version 0 for segwit. `Rust` is `bech32` 0.12.0, compiled by rustc 1.97 with LTO. Rattle always assumes a processor
with AVX2, and the last column lets rustc assume it too. Each figure is the best of three runs, each the best of nine.

| Call | Length | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `segwit::encode` | 20 bytes | 576 ns | 379 ns | 346 ns |
| `segwit::decode` | 20 bytes | 492 ns | 539 ns | 544 ns |
| `segwit::encode` | 32 bytes | 783 ns | 555 ns | 506 ns |
| `segwit::decode` | 32 bytes | 719 ns | 786 ns | 804 ns |
| `encode` | 5 bytes | 232 ns | 179 ns | 169 ns |
| `decode` | 5 bytes | 202 ns | 234 ns | 249 ns |
| `encode` | 100 bytes | 1.96 µs | 1.23 µs | 1.13 µs |
| `decode` | 100 bytes | 1.85 µs | 2 µs | 2.04 µs |
| `encode` | 600 bytes | 12.5 µs | 6.73 µs | 6.08 µs |
| `decode` | 600 bytes | 10.3 µs | 11.1 µs | 11.3 µs |

Where this port is slower: encoding, at every length. It is 1.3 times slower than Rust for 5 bytes, 1.4 to 1.5 times
for a segwit address, 1.6 times for 100 bytes and 1.9 times for 600 bytes, and 1.4 to 2.1 times slower than Rust with
AVX2. Its `write` builds the string a byte at a time, with a check of the room at each push. Decoding is faster here,
by 8 % to 16 %. The machine was shared with other work while it ran.

## FAQ

**Why does `decode` take a string with bits set in its padding?** The crate's `decode` doesn't check them, and drops the
bits past the last byte. `segwit::decode` checks them, as BIP 350 asks.

**Why is the HRP of a decoded string in upper case?** It is given back as it was written. Both cases stand for the
same HRP, and the residue is the same.

**Is it constant time?** No. The code branches on each character and reads a table indexed by it. Bech32 strings are
seldom secret, but don't use it where the time can be measured and matters.

**Which of the crate's advisories does this rule out?** RustSec lists none for `bech32`.

## Security

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/bech32-rattle/security/advisories/new)
and not in a public issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The interface and the algorithm are those of the Rust crate
[`bech32`](https://github.com/rust-bitcoin/rust-bech32) by Clark Moody and the rust-bitcoin developers, under MIT,
whose notice is in [`licenses/bech32`](licenses/bech32). [THIRD_PARTY.md](THIRD_PARTY.md) has the details.
