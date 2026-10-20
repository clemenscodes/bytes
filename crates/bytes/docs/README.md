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
blocks](./BUILDING_BLOCKS.md) covers what each one claims, what none of them
does, and why an offset is not in the list.

## What it is for

Bytes that fall short yield an error rather than a zero, and a
conversion that can lose a value happens at one point with a name on it.

`crates/knowledge`, `crates/sony`, `crates/xbreak` and most adapters are
built on it, and each one wraps these blocks again in its own words, because an
alignment, a page and an archive belong to a format and not here.

## What is not here

**No type for the endianness.** `Integer` is the one block that folds its bytes into a
value, and it folds big endian inside each conversion into a number of Rust, through
`from_be_bytes`. No other block folds at all. Where a value this repository reads is
not big endian it is no value of a format at all, and [the building
blocks](./BUILDING_BLOCKS.md) names it.

**No offset.** Every offset here is counted from something different, an archive, a
page, a heap, a signed file, an executable. A type that claimed a base would claim
what it cannot know, so a format wraps `Integer<LENGTH>` and asserts its own.
