License texts for linked crates that ship no license file, copied unchanged from the commit each published version was built from, as its `.cargo_vcs_info.json` records:

- `yrs.txt`: `LICENSE` of [y-crdt](https://github.com/y-crdt/y-crdt) at commit `0ab918a9df9976f00bd94575dad7dc9d106502ce`, for `yrs` 0.28.1.
- `r-efi.txt`: `AUTHORS` of [r-efi](https://github.com/r-efi/r-efi) at commit `7e1b0322d31d625f81a5656096330934f9cd835d`, for `r-efi` 6.0.0. It holds the crate's licenses and copyright holders.

`tests/common/notices.rs` fails on a linked crate that ships no license file and has no text here.
