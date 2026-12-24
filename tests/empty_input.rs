use bfreq::{count_reader, ByteStats};

#[test]
fn empty_reader_has_zero_total_and_entropy() {
    let counts = count_reader(&b""[..]).unwrap();
    let stats = ByteStats::from_counts(counts);
    assert_eq!(stats.total, 0);
    assert_eq!(stats.entropy_bits_per_byte(), 0.0);
    assert!(stats.top(16).is_empty());
}
