# bytes

The bytes every format is made of, as types of Rust: a byte, exactly as many bytes as a format
states, a blob as long as its file, and the integers and pointers they fold into. Every format that
is read or written on top of them names what its bytes mean in types of its own.

What the crate is, is in [`crates/bytes`](./crates/bytes/README.md) and its book.

## Using it

```toml
[workspace.dependencies]
bytes = { git = "https://github.com/clemenscodes/bytes", tag = "v0.0.5" }
```

Two crates that exchange a value of `bytes` name the same tag, because the same type of two tags is
two types.

## Working on it

```
nix develop
cargo nextest run --profile debug
moon ci --downstream deep --include-relations
```

The last command is the gate of the tree. `CLAUDE.md` and the files directly in `docs` state the
rules: `STYLE.md`, `ARCHITECTURE.md`, `GATES.md`, `TOOLCHAIN.md`, `OUTPUTS.md` and `ROADMAP.md`.
