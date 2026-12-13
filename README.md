# rsemu-dev-amiga

[![CI](https://github.com/rsemu/rsemu-dev-amiga/actions/workflows/ci.yml/badge.svg)](https://github.com/rsemu/rsemu-dev-amiga/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/rsemu-dev-amiga.svg)](https://crates.io/crates/rsemu-dev-amiga)
[![docs.rs](https://img.shields.io/docsrs/rsemu-dev-amiga)](https://docs.rs/rsemu-dev-amiga)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Commodore Amiga chipset and boards for the rsemu emulator.

Part of [rsemu](https://github.com/rsemu/rsemu), a multiplatform emulator in
pure Rust built bottom-up on a generic framework. rsemu is split into one
crate per family (CPU cores, device families, buses, host frontends), each in
its own repository under [github.com/rsemu](https://github.com/rsemu), so a
program can depend on exactly the parts it runs. `rsemu` itself is the CLI and
browser frontend over all of them.

## Using it

Add these dependencies to `Cargo.toml`.

```toml
[dependencies]
rsemu-core = "0.2"
rsemu-dev-amiga = { version = "0.2", features = ["dev-amiga", "dev-mos8520"] }
```

Put this in `src/main.rs` and run `cargo run` to check the registered classes.

```rust
use rsemu_core::machine::Catalog;

fn main() -> rsemu_core::Result<()> {
    let mut catalog = Catalog::new();
    rsemu_dev_amiga::register(&mut catalog)?;
    assert!(catalog.registry().get("amiga.agnus").is_some());
    assert!(catalog.registry().get("mos.8520").is_some());
    Ok(())
}
```

The crate's `register` function calls `amiga::register` for `dev-amiga`
and `mos::register` for `dev-mos8520`. Call either module directly to
register just that family.

Component features include `dev-amiga`, `dev-amiga-floppy`, `dev-amiga-gayle`,
`dev-amiga-ide`, `dev-mos8520`, `machine-amiga-a1200`, `machine-amiga-a3000`,
`machine-amiga-a4000`, `machine-amiga-a4000t`, `machine-amiga-a500`,
`machine-amiga-a500plus`, `machine-amiga-a600`.
The only default feature is `std`. See [Cargo.toml](Cargo.toml) for the full
feature list. For a `no_std` build with `alloc`, set `default-features = false`
on both dependencies and keep the component features you need.

The rsemu dependencies declared by this crate are `rsemu-core`,
`rsemu-cpu-m68k`, `rsemu-dev-storage`.

## Developing

Clone [rsemu-dev](https://github.com/rsemu/rsemu-dev) and run these commands
from its root.

```sh
./clone-all.sh
cd crates/rsemu-dev-amiga
cargo test --all-features
```

The script checks out the crates side by side and writes
`crates/.cargo/config.toml`. Run Cargo inside the crate directory to use
the local dependencies. Each checkout has its own Git history.

See [the project guidelines](https://github.com/rsemu/rsemu/blob/master/CLAUDE.md)
for design rules, source provenance and commit conventions.

## License

MIT. See [LICENSE](LICENSE).
