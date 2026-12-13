# studio

One UI system for every app, built on [Rune](https://github.com/anomalyco/rune).

- `crates/ui` (`studio-ui`): the library apps depend on. Tokens and components land here one at a time.
- `apps/studio`: the Studio, which shows every foundation and component with its properties, states and code.
- `web` (`@studio/react`): the same tokens and components for React, generated from `crates/ui` (see `web/README.md`).

```sh
cargo run                                   # open the Studio
cargo run -- --list-scenes                  # pages it can render headless
cargo run -- --snap out.png --scene sample  # render one to a PNG
```

Rune is pre-release and pinned to one `dev` rev in `Cargo.toml`; every Rune line there (deps and
`[patch.crates-io]`) must share it. It needs Rust 1.99.1 (`rust-toolchain.toml`).
