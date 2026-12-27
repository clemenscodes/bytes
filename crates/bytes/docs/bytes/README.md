# Bytes

`Bytes<LENGTH>` is exactly that many bytes. `Bytes::try_from(&blob)` reads them from a blob of the same
length, and a blob of any different length is a `BytesError::Length` with both counts.

`read_chunk` and `write_chunk` copy bytes at an offset the compiler checks against the length, and
`reverse_bytes` turns their order around. `highest_bit` is the bit that is worth the most.

```rust
let bytes = Bytes::<8>::from([0x1C, 0x35, 0xCF, 0xCB, 0x00, 0x00, 0x00, 0x05]);
let chunk = bytes.read_chunk::<4, 4>();
```

`Bytes` and `Integer` of one length meet under `&`, `|`, `^`, `!`, `<<` and `>>` and the assigning form of
each. The length is a part of the type, so a mask of a different length does not compile.

`try_decode_text` turns letters into a text up to the first zero byte. A byte that is no letter is a
`BytesError::Letter`, wherever it is, and there is no text.

Bytes read as two upper-case hexadecimal digits for every byte, and cross serde as that text.
`Bytes::new` is a `const fn`, so a format can state its bytes at compile time.
