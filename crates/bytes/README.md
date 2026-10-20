# bytes

What every format of this repository is made of. It knows about bytes and it knows
nothing about any format, which is the only reason every format can be built on it.

| | |
|---|---|
| package | `bytes` |
| directory | `crates/bytes` |
| moon | `bytes` |
| kind | a library |

## The blocks

```
Byte              one byte
Bytes<LENGTH>     exactly that many of them, fewer or more yield an error
Blob              bytes whose count the file settles
Integer<LENGTH>   those bytes as one value, big endian
Pointer<LENGTH>   the address a format states, eight bytes where nobody states otherwise
Unknown<LENGTH>   bytes whose meaning was not read
```

Each adds exactly one claim to the one beneath it. [The building
blocks](./docs/BUILDING_BLOCKS.md) covers what each one claims and what none of
them does.

They are an addition to the numbers of Rust and never a replacement, so
`u8`, `u16`, `u32` and `u64` cross in both directions and every standard function of
theirs stays within reach.

```rust
let integer = Integer::<4>::from([0x00, 0x00, 0x0A, 0x79]);
let ones = u32::from(integer).count_ones();
```

## What it is for

Bytes that fall short yield an error rather than a zero, and a
conversion that can lose a value happens at one point with a name on it.

`crates/knowledge`, `crates/sony`, `crates/xbreak` and most adapters are
built on it, and each one wraps these blocks again in its own words, because an
alignment, a page and an archive belong to a format and not here.

## What is not here

**Nothing that knows what an offset is counted from.** An offset in an archive, in a
page, in a heap, in a signed file and in an executable are different bases. A type
here that claimed a base would claim what it cannot know, so a format wraps
`Integer<LENGTH>` in its own type and asserts its own base.

**No alignment.** An alignment belongs to the format that measured it, for the same
reason.
