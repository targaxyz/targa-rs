# targa-rs

The Targa toolkit against spam, scams and abuse, for Rust.

This repository holds:

- [`targa`](crates/targa): every tool in one dependency, with `scan(text)`
  to run them on a message in one call. Start here.
- [`targa-finding`](crates/targa-finding): the one result type every tool returns.

Each tool has its own repository:
[targa-unmask-rs](https://github.com/targaxyz/targa-unmask-rs),
[targa-contacts-rs](https://github.com/targaxyz/targa-contacts-rs),
[targa-links-rs](https://github.com/targaxyz/targa-links-rs),
[targa-lookalike-rs](https://github.com/targaxyz/targa-lookalike-rs),
[targa-wording-rs](https://github.com/targaxyz/targa-wording-rs),
[targa-payments-rs](https://github.com/targaxyz/targa-payments-rs),
[targa-qr-rs](https://github.com/targaxyz/targa-qr-rs),
[targa-profile-rs](https://github.com/targaxyz/targa-profile-rs).

## Rust versions

Rust 1.71 or later for every crate with its default features. The `qr`
feature of `targa` needs Rust 1.85.1, because the QR decoder does. CI tests
default features on stable and 1.71, and every feature on stable and 1.85.1.

## Releases

A GitHub release publishes one crate to crates.io, named by its tag:
`<crate>-v<version>`, for example `targa-finding-v0.1.0` or `targa-v0.1.0`.
The version must match the crate's `Cargo.toml`.

MIT licence. Built and used by [Targa](https://targa.dev).
