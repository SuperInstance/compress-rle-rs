# Changelog

## 0.2.0

- `decode::basic_rle` and `decode::packbits` return `None` for malformed input instead of an empty vector.
- Bitmap encoders return `None` for pixels other than 0 or 1 and for sizes the format cannot hold.
- `decode_bitmap` rejects left-over bytes.
- `compression_ratio` reports the real encoded size of runs over 255.
- `basic::decode` returns `Option`; impossible sizes no longer panic.
- Licence is MIT.
