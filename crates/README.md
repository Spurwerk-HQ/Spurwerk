# Crates

The product's crates, one folder per crate, named as in
[04 §3](../docs/plan/04-architecture.md#3-crates-cargo-workspace) without the prefix `spwk-`. What
a crate is for stands in its crate-level documentation. Every crate opts into the workspace lints
and names its layer and kind under `[package.metadata.spwk]`
([07 §2.2](../docs/plan/07-modularity-and-extensibility.md#22-crate-metadata-and-the-architecture-test)).
