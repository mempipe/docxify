License texts the generator cannot read from a crate's package, copied unchanged from their source:

- `yrs.txt`: `LICENSE` of [y-crdt](https://github.com/y-crdt/y-crdt) at commit `0ab918a9df9976f00bd94575dad7dc9d106502ce`, for `yrs` 0.28.1.
- `rust.txt`: `LICENSE-MIT` of [Rust](https://github.com/rust-lang/rust) at tag `1.100.0`, the release `rust-toolchain.toml` pins, for the standard library the module links. Take it again from the new tag when the toolchain changes.
- `rust-unicode.txt`: `LICENSES/Unicode-3.0.txt` of Rust at tag `1.100.0`, which `REUSE.toml` there applies to `library/core/src/unicode/unicode_data.rs`. Take it again from the new tag too.
- `r-efi.txt`: `AUTHORS` of [r-efi](https://github.com/r-efi/r-efi) at commit `7e1b0322d31d625f81a5656096330934f9cd835d`, for `r-efi` 6.0.0. It holds the crate's licenses and copyright holders.

`tests/common/notices.rs` fails on a linked crate that ships no license file and has no text here.
