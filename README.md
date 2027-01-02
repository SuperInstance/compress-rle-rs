# compress-rle-rs

Run-length encoding: store "six As" instead of AAAAAA. Three formats: plain
(count, byte) pairs, PackBits as used by TIFF and old Mac files, and a format for
black-and-white image rows.

No dependencies.

## Quick start

```toml
[dependencies]
compress-rle-rs = "0.2"
```

```rust
use compress_rle_rs::{decode, encode};

let data = b"AAAAAABBBBCCD";

// Plain: two bytes per run.
let plain = encode::basic_rle(data);
assert_eq!(plain, [6, b'A', 4, b'B', 2, b'C', 1, b'D']);
assert_eq!(decode::basic_rle(&plain).unwrap(), data);

// PackBits: also good when much of the data does not repeat.
let packed = encode::packbits(data);
assert_eq!(decode::packbits(&packed).unwrap(), data);

// One row of a black-and-white image: how many 0s, how many 1s, and so on.
let row = [0, 0, 0, 0, 0, 1, 1, 1, 0, 0];
let runs = encode::bitmap_scanline(&row).unwrap();
assert_eq!(runs, [5, 3, 2]);
assert_eq!(decode::bitmap_scanline(&runs, row.len()).unwrap(), row);
```

`cargo run --example which_format` compares the sizes on three kinds of data.

## Which format

| Your data | Use | Worst case |
|---|---|---|
| long runs of the same byte | `basic_rle` | twice the size, when nothing repeats |
| runs mixed with text or noise | `packbits` | about 1 byte extra per 128 |
| pixels that are only 0 or 1 | `bitmap_scanline`, `bitmap_full` | larger than the input if the row alternates, because each run takes a byte |

Run-length encoding only helps when bytes repeat side by side. For ordinary text use
one of the crates under "Where it fits".

## API

| Call | Result |
|---|---|
| `encode::basic_rle(&[u8])` | `Vec<u8>`: count, value, count, value. Runs over 255 are split |
| `decode::basic_rle(&[u8])` | `Option<Vec<u8>>`; `None` if the length is odd |
| `encode::packbits(&[u8])`, `decode::packbits(&[u8])` | `Vec<u8>`, `Option<Vec<u8>>` |
| `packbits::encoded_size(&[u8])` | the packed size, without packing |
| `encode::bitmap_scanline(&[u8])` | `Option<Vec<u8>>`; `None` if a pixel is not 0 or 1 |
| `decode::bitmap_scanline(&[u8], width)` | `Option<Vec<u8>>`; `None` if the runs do not add up to `width` |
| `encode::bitmap_full(&[Vec<u8>])`, `decode::bitmap_full(&[u8])` | a whole image, row by row |
| `basic::encode(&[u8])`, `basic::decode(&[RlePair])` | the runs as `(usize, u8)` pairs instead of bytes |
| `basic::run_count(&[u8])` | how many runs there are |

Every decoder returns `None` on input it cannot read.

## Where it fits

- [compress-lz77-rs](https://github.com/SuperInstance/compress-lz77-rs) finds repeats that are not side by side.
- [compress-huffman-rs](https://github.com/SuperInstance/compress-huffman-rs) gives common bytes shorter codes. Running it after this crate can shrink the result further.

See [CHANGELOG.md](CHANGELOG.md) for changes.

## License

MIT
