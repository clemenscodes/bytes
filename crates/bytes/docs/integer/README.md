# The integer

`Integer<LENGTH>` is bytes read as one value without a sign, big endian. Any length is a type: an
integer of forty bytes compares and reads as text like every other.

It crosses into a number of Rust only where that number fits it:

| Length | Number of Rust |
|---|---|
| 1 | `u8` |
| 2 | `u16` |
| 3 and 4 | `u32` |
| 5 to 8 | `u64` |

Each of these lengths crosses into a `usize` as well. No crossing loses a value, so none is an error.
From Rust, `u8`, `u16`, `i32`, `u32`, `u64` and `usize` cross into the integer of their own length.

```rust
let integer = Integer::<4>::from([0x00, 0x00, 0x0A, 0x79]);
let value = u32::from(integer);
```

An integer reads as `0x` and two digits for every byte, `0x00000A79`. The `0x` marks a value, so the
types that claim no value read without it. It crosses serde as the text of its bytes.
`Integer::new` is a `const fn`.
