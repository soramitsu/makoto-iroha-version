# Versioned Iroha binary containers in Makoto

The Kamotsu package `iroha_version` implements the first-release binary version policy used in Iroha. A leading byte of 1 selects V1. An empty input yields `NotVersioned`. An unknown byte yields its original value and a span covering all the input. A decoder that has removed an outer envelope can pass its original byte buffer and span to `open_with_raw` for the unsupported-version diagnostic.

The caller owns the payload codec. Use the returned V1 span for typed decoding and pass its final absolute cursor to `version_wire::consumed` to reject truncated or trailing bytes. `version_wire::encode` prepends the V1 byte to an already encoded payload and checks destination capacity before writing. The data-model library uses the same dispatch before checking the full typed and checksummed `SignedBlockWire` frame.

`version_diagnostic` reads and writes the canonical compact Norito payloads for Rust's `RawVersioned::NoritoBytes` and `UnsupportedVersion`. The retained raw variant has u32 tag 1 and carries every original byte, including empty content. Slice bounds and output capacity are explicit. Rust's allocation and scoped resource-error classification remain outside this port.

## Use with Kamotsu

Clone the sibling libraries, then run the package tests with the matching toolchain.

```sh
git clone https://github.com/soramitsu/makoto-sha2.git sha2
git clone https://github.com/soramitsu/makoto-simdutf8.git simdutf8
git clone https://github.com/soramitsu/makoto-norito.git norito
git clone https://github.com/soramitsu/makoto-iroha-version.git iroha_version
kamotsu --package iroha_version test --native
```

Add the dependency to a sibling application's `Kamotsu.toml`.

```toml
[dependencies]
iroha_version = { path = "../iroha_version" }
```

## Compare with Rust

From an Iroha checkout, run the following with `IROHA_VERSION` pointing to this repository and `KAMOTSU` to the compiler executable.

```sh
cargo build -p iroha_version --locked
python3 "$IROHA_VERSION/conformance/check.py" --deps target/debug/deps --kamotsu "$KAMOTSU"
```

The comparison exercises every leading version, empty input, truncated and trailing bodies, minimum and maximum u32 payloads, custom raw-source diagnostics and both directions of the compact diagnostic encoding across length-prefix boundaries.

[Apache License 2.0](LICENSE)
