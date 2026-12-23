# Cargo configuration

`config.toml` holds the alias `cargo xtask` and the compiler option that links the C runtime
statically into Windows programs, which a manifest cannot hold. Other settings that change what a
build produces belong in the workspace manifest, where Cargo records them. The environment variable
`RUSTFLAGS` replaces the option, so a package is built without it.
