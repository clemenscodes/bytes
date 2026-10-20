# The building blocks

Every format this repository reads is bytes on a disc, and every one of them read
those bytes its own way. This crate is what they have in common, and nothing
else. It knows about bytes and it knows nothing about any format.

## Why there is a crate at all

Before it existed the same lines appeared over and over across the repository.

```rust
let Some(word) = archive.get(index..index + 4) else {
    return 0;
};
u32::from_be_bytes(word.try_into().unwrap_or_default()) as usize
```

Every copy of those lines had the same faults. A field past the end gives back
zero, and a zero is a value a field can also truly have, so the caller cannot tell a
field of zero from a field that was never there. The cast at the end can lose a value
and nothing in those lines names it.

## What each block claims

Each one adds exactly one claim to the one beneath it, and nothing may claim what it
has not measured.

```
Byte              one byte
Bytes<LENGTH>     exactly that many of them
Blob              bytes whose count the file settles
Integer<LENGTH>   those bytes as one value, big endian
Pointer<LENGTH>   the address a format states, eight bytes where nobody states otherwise
Unknown<LENGTH>   bytes whose meaning was not read
```

**`Byte` is one byte.** It keeps a `u8` and nothing else, it crosses into that `u8` and
back, and it is shown as two upper case hexadecimal digits. A byte up to seven bits of
ones is a letter and a byte with its high bit set is none, so bytes read as a text end
at the first zero byte and one byte that is no letter makes an error of all of the text.

```rust
let bytes = Bytes::<4>::from([0x50, 0x53, 0x46, 0x00]);
assert_eq!(bytes.try_text().unwrap(), "PSF");
```

**`Bytes<LENGTH>` is exactly that many bytes.** Fewer are not those bytes and more are
not either, so a blob of a different length yields an error rather than bytes padded or
cut. That one error is all of what it does and everything else is built on it.

**`Blob` is bytes whose count the file settles.** Every `TryFrom` in this crate reads
from one, and each of them fails on a blob that is not exactly the length the block
claims.

```rust
let blob = Blob::from(vec![0x0A, 0x79]);

let bytes = Bytes::<2>::try_from(&blob).unwrap();

assert_eq!(bytes, Bytes::<2>::from([0x0A, 0x79]));
```

**`Integer<LENGTH>` is those bytes as one value.** Any `LENGTH` is a type, and only the
crossings into a number of Rust stop at eight. Three, five, six and seven are folded by
hand, because `u8`, `u16`, `u32` and `u64` are one, two, four and eight bytes and none
of them is five, while a Sony archive of ten gigabytes states its offsets in five.

**`Pointer<LENGTH>` is the address a format states.** It keeps an `Integer<LENGTH>` and
hands that integer over as its address, and it is eight bytes where nobody states
otherwise.

```rust
let pointer = Pointer::<4>::from([0x00, 0x01, 0x0A, 0x79]);

assert_eq!(usize::from(pointer), 68217);
```

**`Unknown<LENGTH>` is bytes whose meaning was not read.** It keeps them exactly as
they were found, because nothing else can put them back.

## What they do with one another

**They meet under every bit operation Rust has.** `Byte`, `Bytes<LENGTH>` and
`Integer<LENGTH>` take `&`, `|`, `^`, `!`, `<<` and `>>` and the assign form of each.
A pair meets only where both are the same length, because the length is part of the
type. Nothing here adds, takes or multiplies.

```rust
let one = Bytes::<2>::from([0b1100, 0b1100]);
let other = Bytes::<2>::from([0b1010, 0b1010]);

assert_eq!(one & other, Bytes::<2>::from([0b1000, 0b1000]));
assert_eq!(!one, Bytes::<2>::from([0b11110011, 0b11110011]));
```

**A format can state some of them at compile time.** `Byte::new` takes the byte, and
`Bytes::new` and `Integer::new` take the bytes. `Pointer` and `Unknown` have no such
constructor.

```rust
const INTEGER: Integer<2> = Integer::new([Byte::new(0x0A), Byte::new(0x79)]);
```

A constructor at compile time cannot go through `From`, because `From::from` is not
`const`, which is why these exist beside the conversions rather than instead of them.

## What none of them does

**`Integer` is the one block that folds.** There is no type for the endianness in this
crate at all. A value has to be folded from some end, and `Integer` folds big endian
inside each `From<Integer<N>>` through `from_be_bytes`. `Byte`, `Bytes`, `Blob` and
`Unknown` keep bytes and never fold them, and `Pointer` folds only through the integer
it keeps. Nearly every value this repository reads is big endian, and where one is
not, it is no value of a format at all. The first four bytes of a digest cross little
endian, and they stay where they are in `crates/sony`.

**An integer of one byte has no endianness.** An endianness is the order of the bytes
within a value of several bytes, and one byte has nothing to put in an order, being read
as one value by every machine alike. That is no case at all rather than a trivial one, so
`From<Integer<1>> for u8` hands the byte over and names neither end, and every crossing
from two bytes through eight folds big endian.

**None of them checks an alignment.** An alignment belongs to a format that measured
it, and nothing here asserts one.

**None of them knows what it is counted from.** An offset in an archive, in a page, in
a heap, in a signed file and in an executable are different bases. A type here
that claimed a base would be claiming what it cannot know, so a format wraps
`Integer<LENGTH>` in its own type and asserts its own base.

## What is shown for free

Every block shows itself, and a format that is made of them shows itself without a
line of formatting of its own.

| Block | Shows |
|---|---|
| `Byte` | `0A` |
| `Bytes<4>` | `00000A79` |
| `Blob` | `0A79` |
| `Integer<4>` | `0x00000A79` |
| `Integer<40>` | `0x` and eighty digits |
| `Pointer<4>` | `0x00000A79` |
| `Unknown<4>` | `00010AFF` |

The spelling is the one the repository writes everywhere, two upper case hexadecimal
digits to the byte, as `Digest` in `crates/sony` writes it. The `x` of the `0x` is a marker and not a digit, so
it stays lower case.

**The `0x` marks a value and nothing else does.** `Integer` and `Pointer` write it,
because each of them claims that its bytes are one value. `Byte`, `Bytes`, `Blob` and
`Unknown` claim nothing about what their bytes mean, so they write the digits and no
marker. Exactly one `Display` writes it, the one of `Integer`, and `Pointer` hands its
own showing to the integer it keeps, so a `0x0x` cannot come about.

**Nothing here writes a decimal number.** Every `Display` in this crate is
hexadecimal.

## Where the bottom is

`Byte` is the one type that keeps a number of Rust, a `u8`, and that is where the
bottom is. `Bytes<LENGTH>` is an array of bytes and `Blob` is a list of them, and
`Integer`, `Pointer` and `Unknown` are built on those two. What keeps a bare number
all the same is Rust's own vocabulary rather than this crate's. A const generic
parameter, because Rust writes the length of an array that way. And an
`impl From<..>`, because somewhere a value has to be handed over.

An integer reaches a `usize` through the number of Rust it fits, so a `usize` can be
read out of an integer of one byte through eight and out of no other, which is the
same eight and for the same reason.

**An integer has no longest.** Any `LENGTH` is a type, so `Integer<40>` is one, and it
keeps its bytes, compares and shows itself like every other. What it cannot do is
cross into a number of Rust, because nothing Rust has would fit forty bytes. That is
all of the rule and there is no check to forget, because the conversions exist
only where they are total.

```
impl From<Integer<1>> for u8      one byte, and no endianness, the end is the beginning
impl From<Integer<2>> for u16
impl From<Integer<3>> for u32     Rust has no u24, so the next one up
impl From<Integer<4>> for u32
impl From<Integer<5>> for u64     the offset a Sony archive states
impl From<Integer<6>> for u64
impl From<Integer<7>> for u64
impl From<Integer<8>> for u64
```
