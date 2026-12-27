# The blob

`Blob` contains bytes whose count a file or a caller determines, no byte at all included.
`Blob::zeroes(length)` is a blob of zero bytes, and a blob comes from arrays, vectors and slices of `u8`
and from `Bytes`.

| Method | What it does |
|---|---|
| `try_read_bytes::<LENGTH>(offset)` | copies `Bytes<LENGTH>` at an offset |
| `try_read_chunk(offset, length)` | copies a blob of a length at an offset |
| `try_read_blob(offset)` | copies everything from an offset to the end |
| `try_write_blob(offset, blob)` | copies a blob into this one at an offset |
| `try_decode_text()` | turns letters into a text up to the first zero byte |
| `truncate_blob(length)` | shortens the blob, and changes nothing where it is short enough |
| `maybe_byte(index)` | the byte at an index, or nothing after the end |

A read or a write that does not fit is a `BlobError::Length`. Its reality is the count of bytes there are
from the offset on, zero where the offset is after the end, and its expectation the count the call
demands. For `try_read_blob` the reality is the length of the blob and the expectation the offset. A
write that is an error changes no byte.

A blob reads as hexadecimal text and crosses serde as a sequence of bytes.
