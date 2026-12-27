# The pointer

`Pointer<LENGTH>` is the address a format states, of four or of eight bytes, and of eight where nobody
states a length. It contains an `Integer<LENGTH>`, which `address` yields, crosses into a `usize`, and
reads as that integer. It knows no base the address is counted from.

```rust
let pointer = Pointer::<4>::from([0x00, 0x01, 0x0A, 0x79]);
let address = usize::from(pointer);
```
