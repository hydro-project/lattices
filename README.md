# lattices

Ergonomic and composable lattice types for Rust, originally developed as part of the
[Hydro Project](https://hydro.run/).

| Crate | Description |
|---|---|
| [`lattices`](lattices/) ([crates.io](https://crates.io/crates/lattices), [docs.rs](https://docs.rs/lattices)) | Lattice data types and traits. |
| [`lattices_macro`](lattices_macro/) ([crates.io](https://crates.io/crates/lattices_macro)) | `#[derive(Lattice)]` and related derive macros. |

See [`lattices/README.md`](lattices/README.md) for an overview and [`docs/lattice_math.md`](docs/lattice_math.md)
for an introduction to the underlying math.

This repository was split out of [hydro-project/hydro](https://github.com/hydro-project/hydro) with its
history preserved; `#123`-style references in older commit messages have been rewritten to
`hydro-project/hydro#123`.

## Development

```sh
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo clippy --lib --no-default-features -- -D warnings  # `no_std` (tests require `std`)
cargo clippy -p lattices --lib --no-default-features --features alloc -- -D warnings
cargo +nightly fmt --all
```
