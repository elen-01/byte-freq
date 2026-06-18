use bfreq::{count_reader, parse_args, ByteStats, BYTE_VALUES};

#[test]
fn counts_bytes_from_reader() {
    let data = b"aab\x00\xff";
    let counts = count_reader(&data[..]).unwrap();
    assert_eq!(counts[b'a' as usize], 2);
    assert_eq!(counts[b'b' as usize], 1);
    assert_eq!(counts[0], 1);
    assert_eq!(counts[255], 1);
}

#[test]
fn entropy_of_single_symbol_is_zero() {
    let mut counts = [0u64; BYTE_VALUES];
    counts[65] = 4;
    let stats = ByteStats::from_counts(counts);
    assert_eq!(stats.entropy_bits_per_byte(), 0.0);
}

#[test]
fn entropy_of_even_split_is_one_bit() {
    let mut counts = [0u64; BYTE_VALUES];
    counts[0] = 50;
    counts[1] = 50;
    let stats = ByteStats::from_counts(counts);
    assert!((stats.entropy_bits_per_byte() - 1.0).abs() < 1e-12);
}

#[test]
fn top_sorts_by_count_then_byte() {
    let mut counts = [0u64; BYTE_VALUES];
    counts[1] = 2;
    counts[2] = 2;
    counts[3] = 5;
    let stats = ByteStats::from_counts(counts);
    assert_eq!(stats.top(2), vec![(3, 5), (1, 2)]);
}

#[test]
fn parse_args_defaults_to_sixteen() {
    let config = parse_args(["file.bin"]).unwrap();
    assert_eq!(config.path, "file.bin");
    assert_eq!(config.top, 16);
}

#[test]
fn parse_top_zero_means_all() {
    let config = parse_args(["file.bin", "--top", "0"]).unwrap();
    assert_eq!(config.top, BYTE_VALUES);
}

#[test]
fn reject_unknown_option() {
    assert!(parse_args(["file.bin", "--bad"]).is_err());
}
