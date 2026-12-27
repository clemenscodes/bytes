# Unknown bytes

`Unknown<LENGTH>` is bytes of a format whose meaning nobody has determined. It contains exactly the bytes
that were read, so a file that is written again differs in none of them, and it reads as their
hexadecimal text without the `0x` of a value.
