# bytes

What every format is made of. The crate knows bytes and no format, so every format can build on it.
It belongs to the layer of the domain, which its private module `domain` states, has the tags `bytes`
and `domain`, and declares no port. Every type is a `ValueObject` of `domain_driven_design_application`.

```
Byte              one byte
Bytes<LENGTH>     exactly that many of them, fewer or more are an error
Blob              bytes whose count a file or a caller determines
Integer<LENGTH>   those bytes as one value, big endian
Pointer<LENGTH>   the address a format states, eight bytes where nobody states a length
Unknown<LENGTH>   bytes whose meaning nobody has determined
```

They add to the numbers of Rust and never replace them: `u8`, `u16`, `u32` and `u64` cross in both
directions. No type knows an alignment or the base an offset is counted from, because both belong to a
format, which wraps `Integer<LENGTH>` in a type of its own.

Its tests are pure unit tests, run by `cargo nextest run --profile debug -p bytes`.

## The book

- [Bytes](docs/bytes/README.md), with [the byte](docs/bytes/byte/README.md),
  [the blob](docs/bytes/blob/README.md) and [its capacity](docs/bytes/blob/capacity/README.md)
- [The integer](docs/integer/README.md)
- [The pointer](docs/pointer/README.md)
- [Unknown bytes](docs/unknown/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
