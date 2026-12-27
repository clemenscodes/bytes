# The ubiquitous language

| Word | What it means |
|---|---|
| Address | The integer a pointer states, which names the first byte a pointer points at. |
| Bit | One binary digit of a byte, counted from the lowest one. |
| Blob | Bytes whose count a file or a caller determines, no byte at all included. |
| Byte | Eight bits, the smallest value a format is made of. |
| Bytes | Exactly as many bytes as a format states before a single one is read. |
| Capacity | The count of bytes a blob reserves memory for before it contains them. |
| Chunk | The bytes at an offset and of a length, copied out of a blob or of other bytes. |
| Count | How many bytes a shift passes over. |
| Count Ones | To count the set bits of a byte. |
| Count Zeros | To count the bits of a byte that are not set. |
| Decode Text | To turn letters into a text, up to the first zero byte. |
| Deserializer | What an integer or bytes are read back from through serde. |
| Deserializer Type | The type of a deserializer. |
| Expectation | The count of bytes a length demands, which an error states beside the reality. |
| Highest Bit | The bit of a byte that is worth the most. |
| Index | The count of bytes or of bits in front of a single one. |
| Integer | Bytes read as one value without a sign, big endian, of any length. |
| Is Empty Blob | Whether a blob contains no byte at all. |
| Is Letter | Whether a byte is a letter. |
| Is Zero | Whether every byte of a value is zero. |
| Length | The count of bytes of a value, and the error of a count that differs from it. |
| Letter | One byte of ASCII, whose highest bit is not set, and the error of a byte that is none. |
| Mask | Bytes that meet other bytes in a bit operation, one bit for every bit. |
| Maybe Bit | The bit of a byte at an index, or nothing where a byte has no such bit. |
| Maybe Byte | The byte of a blob at an index, or nothing where a blob has no such byte. |
| Neighbour | The byte beside another one, on the side a shift comes from. |
| Offset | The count of bytes in front of a value. |
| Pointer | An address as a format states it, of four or of eight bytes. |
| Read Blob | To copy the bytes from an offset to the end of a blob. |
| Read Bytes | To copy as many bytes as a format states out of a blob at an offset. |
| Read Chunk | To copy a chunk out of a blob or out of other bytes. |
| Reality | The count of bytes there are, which an error states beside the expectation. |
| Reverse Bytes | To turn the order of bytes around. |
| Serializer | What bytes are handed to through serde. |
| Serializer Type | The type of a serializer. |
| Shift | The count of bits a byte moves by. |
| Slice Bytes | To borrow the bytes at an offset and of a length from a blob. |
| Tail | The bytes from an offset to the end of a blob. |
| Text | The letters in front of the first zero byte, and the hexadecimal digits a value reads as. |
| Truncate Blob | To shorten a blob to a length. |
| Unknown | Bytes whose meaning nobody has determined. |
| Value | What a byte or an integer is worth as a number of Rust. |
| Write Blob | To copy a blob into another one at an offset. |
| Write Chunk | To copy a chunk into other bytes at an offset. |
| Zero | The byte or the bytes without a single set bit. |
| Zeroes | A blob of a length whose every byte is zero. |
