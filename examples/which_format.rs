//! How large each format makes three kinds of data.
use compress_rle_rs::encode;

fn main() {
    let runs = [vec![0u8; 300], vec![7u8; 200]].concat();
    let text = b"The quick brown fox jumps over the lazy dog.".to_vec();
    let mixed = [text.clone(), vec![b'-'; 60], text.clone()].concat();

    println!(
        "{:<12} {:>6} {:>6} {:>9}",
        "data", "before", "plain", "packbits"
    );
    for (name, data) in [("long runs", runs), ("text", text), ("mixed", mixed)] {
        println!(
            "{:<12} {:>6} {:>6} {:>9}",
            name,
            data.len(),
            encode::basic_rle(&data).len(),
            encode::packbits(&data).len()
        );
    }
}
