# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

> [!IMPORTANT]
> **Only tested, not proved:** that the port gives the same results as the Rust crate. Its 427,918 cases agree, but
> the contracts speak of the definition, not of the crate. **Neither proved nor tested:** the messages of the errors
> (`Display`), and anything about time. Characters that aren't ASCII are covered by the proofs, but not by the tests.

## What is proved

**Encoding gives exactly the string**, for every HRP and every slice of bytes: the HRP in the case asked for, the
separator, the bytes in symbols of five bits, and the checksum of Bech32 or of Bech32m, or `TooLong` when the string
would pass 1023 characters. The contracts are in [`bech32/src/lib.rt`](bech32/src/lib.rt), and the string is defined in
[`bech32/specs/Lib.antt`](bech32/specs/Lib.antt). `encoded_length` gives its length.

**Decoding gives exactly the HRP and the bytes, or exactly the error**, for every string. The definition says which
strings are refused, in the order in which the crate checks them: a character with no symbol after the separator, both
cases, no separator, an HRP that is empty, longer than 83 characters, not ASCII, outside `!` to `~` or of both cases,
a string longer than 1023 characters, a checksum shorter than six symbols, and a residue that is neither that of
Bech32 nor that of Bech32m, with its value. Every other string is taken.

**Segwit addresses too.** `segwit::encode` checks the version, the length of the program (2 to 40 bytes, and 20 or 32
for version 0) and the length of the address (90 characters), and writes version 0 with Bech32 and the later ones with
Bech32m. `segwit::decode` checks those, and also that the checksum is the one of its version, that there is data, and
that the padding has at most four bits, which are 0.

**Decoding undoes encoding**, in [`bech32/specs/RoundTrip.antt`](bech32/specs/RoundTrip.antt):

- `decode-encode`: a string that `encode`, `encode_lower` or `encode_upper` writes for an HRP that `Hrp::parse` took
  decodes to that HRP, in the case in which it was written, and to the same bytes.
- `segwit-decode-encode`: an address that `segwit::encode` writes decodes to its HRP in lower case, its version and its
  program.

The steps are laws of their own: `checksum-residue` in [`bech32/specs/Lemmas.antt`](bech32/specs/Lemmas.antt) (the six
symbols of a checksum bring the residue to the target, since a step adds a symbol by `xor`), `byte-back` (a byte comes
back from the three symbols around it), `pad-zero` (the bits of the last symbol past the bytes are 0), and
`chk-written` and `parse-written` (the separator is found where it was written, and the HRP is taken).
[`bech32/proofs/Examples.antt`](bech32/proofs/Examples.antt) has strings and addresses of the test vectors of BIP 173
and BIP 350, valid and refused, computed from the definition.

**They never panic, and always end.** Every index, every subtraction and every product is proved to be in range.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- One function has an `unsafe` block, which turns the bytes of `write` into a `String`. The build asks for a proof that
  they are valid UTF-8, and has it: every byte is ASCII. No crate calls foreign code, sets `proved = False`, lists
  modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does it behave as the Rust crate does? | 427,918 cases give the same results. The contracts say nothing of the crate |
| Is an error's message right? | Nothing. The messages follow the crate's, but have no contract and aren't compared |
| Does the time depend on the data? | Yes: the code branches on each character and reads a table. Don't use it where that matters |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the string.** It is 177 lines. [`bech32/proofs/Examples.antt`](bech32/proofs/Examples.antt) has
  strings of the BIPs that the proof checker computes from it, and the round trip is proved about it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
