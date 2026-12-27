# The byte

`Byte` contains one `u8` and crosses into it and back. It is the one type of this crate that contains a
number of Rust, and it reads as two upper-case hexadecimal digits, `0A`.

`maybe_bit(index)` is a bit counted from the lowest one, and nothing from the eighth index on.
`count_ones` and `count_zeros` count the bits that are set and the bits that are not. A byte iterates
over its bits from the lowest to the highest. A shift by eight bits or more yields a byte of zero.

A byte is a letter where its highest bit is not set, so a letter is ASCII.
