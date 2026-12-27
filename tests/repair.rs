// Written against the fixed signatures: on the old code these fail to
// compile or fail when run.
use compress_rle_rs::{basic, bitmap, decode, encode};

#[test]
fn the_ratio_reports_the_bytes_really_written() {
    for n in [0, 1, 255, 256, 1000, 100_000] {
        let data = vec![0u8; n];
        assert_eq!(
            basic::compression_ratio(&data),
            (basic::encode_compact(&data).len(), n)
        );
    }
}

#[test]
fn truncated_input_is_not_empty_data() {
    assert_eq!(decode::packbits(&[5, 1]), None);
    assert_eq!(decode::basic_rle(&[5]), None);
    assert_eq!(decode::packbits(&[]), Some(vec![]));
}

#[test]
fn bitmaps_round_trip_or_are_refused() {
    let mut seed = 9u64;
    let mut rnd = |n: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 33) % n
    };
    for _ in 0..200 {
        let rows: Vec<Vec<u8>> = (0..rnd(4))
            .map(|_| {
                let mut row = Vec::new();
                for _ in 0..rnd(5) {
                    let pixel = rnd(2) as u8;
                    row.extend(std::iter::repeat_n(pixel, rnd(700) as usize));
                }
                row
            })
            .collect();
        let bytes = encode::bitmap_full(&rows).unwrap();
        assert_eq!(decode::bitmap_full(&bytes), Some(rows));
    }
    assert_eq!(bitmap::encode_scanline(&[2, 2]), None);
    assert_eq!(bitmap::encode_bitmap(&vec![vec![]; 65_536]), None);
    let alternating: Vec<u8> = (0..70_000).map(|i| (i % 2) as u8).collect();
    assert_eq!(bitmap::encode_bitmap(&[alternating]), None);
    assert_eq!(bitmap::decode_bitmap(&[0, 0, 7]), None);
}

#[test]
fn impossible_sizes_are_refused_without_panicking() {
    assert_eq!(bitmap::decode_scanline(&[1], usize::MAX), None);
    assert_eq!(basic::decode(&[(usize::MAX, 0), (usize::MAX, 0)]), None);
    assert_eq!(basic::decode(&[(usize::MAX / 2, 0)]), None);
}
