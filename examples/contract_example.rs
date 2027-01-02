// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use compress_rle_rs::{basic, packbits};
    let data = b"aaabbbbbbcc";
    let pairs = basic::encode(data);
    assert_eq!(basic::decode(&pairs).unwrap().as_slice(), data.as_slice());
    let packed = packbits::encode(data);
    assert_eq!(
        packbits::decode(&packed).unwrap().as_slice(),
        data.as_slice()
    );
}
