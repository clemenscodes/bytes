# The ubiquitous language

| Word | What it means |
|---|---|
| Address | Where something is, eight bytes read as one whole value. It is never how many there are, and the name is the only thing that keeps the two apart. |
| Blob | Bytes whose count the file settles rather than the format. Bytes are the count that is known before a single byte is read, and a blob is every other case, a file as long as it happens to be and a payload as long as the field beside it states. No bytes at all are a blob, because a file of nothing is a file. |
| Byte | One byte. |
| Bytes | Exactly that many bytes and no other count of them. Fewer are not those bytes and more are not either, so bytes that fall short of what they should be are refused rather than padded or cut. Everything else here is made of them. |
| Chunk | A piece of a blob, taken at an offset and of a length, and a blob of its own because the bytes are taken rather than borrowed. A chunk that reaches past the end of what it comes from is no chunk at all rather than a shorter one, because bytes that fall short of what they should be are refused here and never cut down to fit. |
| Count | How many there are. It is never where anything is, and that is the whole of what the name is for, because an address and a quantity are both a usize underneath and nothing but the name keeps them apart. |
| End | Where the letters of a field stop. It is the first zero letter of the field, or the whole field where there is no zero letter in it. |
| Expectation | The count of bytes a length calls for, which an error of a length states beside the reality. |
| Highest Bit | The bit of a byte that moves by the most bits to be worth what the endianness makes it worth. It is the one that moves by seven bits, and it is the one that is set when a subtrahend is applied. |
| Integer | That many bytes read as one whole value without a sign, big endian. Any length is an integer and keeps its bytes, compares and shows itself, and eight of those lengths also cross into a whole number of Rust, one byte into a u8, two into a u16, three and four into a u32 and five through eight into a u64. Every one of those eight crossings is total and cannot fail. A length beyond eight has no whole number of Rust to be, so it has no crossing at all, and that is the truth rather than a gap. A Sony archive of ten gigabytes states an offset in five bytes, which is why five is folded here by hand like every other length. |
| Is | The start of a question a value responds to with yes or no, such as whether a byte is a letter or whether every byte is zero. |
| Length | How many bytes something is. It is a count of bytes, and that is what sets it apart from a count of things. Some are settled by the format and are known before a single byte is, and others are stated by the file itself, because a page writes its own length into a field of its bytes. |
| Letter | One byte of ASCII, so one byte from the zero letter up to seven bits of ones. A byte with its high bit set is no letter, and there is no way into a letter that cannot refuse one, because a letter that is not one is nothing. |
| Letters | The letters before the first zero letter and nothing of the field behind them. A field of sixteen letters with seven read out of it is sixteen letters long and seven letters long at once, which is why it answers both. |
| Mask | Bytes that meet other bytes in a bit operation, one bit for every bit. It is exactly as long as what it meets, and it never has a value of its own, because each of its bits means something only for the bit at the same offset. Which bits are kept, which are set and which are turned over is the whole of what it states. |
| Neighbour | The byte beside another one, on the side a move comes from. Bytes moved by fewer bits than a byte has take the rest of their bits from their neighbour, and a byte at either end has none, which is why what comes in there is zero. |
| Offset | Where something sits, counted in bytes from wherever it is counted from. |
| Ones | The bits of a byte that are set, as counted. |
| Pointer | What names an address, being the bytes a format writes to point at something. A pointer is the field and an address is what it names. |
| Reality | The count of bytes there are, which an error of a length states beside the expectation. |
| Set | Of a bit, that it is one rather than zero. |
| Shift | How many bits a byte moves by to be worth what the endianness makes it worth. It is eight bits for every byte between it and the least weighing end, so the most weighing byte of eight moves by fifty six. |
| Text | Letters as they are written down rather than the bytes underneath. The hexadecimal writing of bytes is a text, because serde moves every byte as two letters and takes it back the same way. |
| Unknown | That what bytes mean was not read. They are kept exactly as they were found, because nothing else can put them back, and that is the whole difference between them and an integer, which keeps a value because the bytes follow from the value. |
| Zero | That every byte is zero. It is said of bytes rather than of a value, because no bytes at all are zero, none of them being otherwise. |
