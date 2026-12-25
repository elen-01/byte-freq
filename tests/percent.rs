use bfreq::ByteStats;

#[test]
fn percentage_uses_total() {
    let mut counts = [0u64; 256];
    counts[0] = 25;
    counts[1] = 75;
    let stats = ByteStats::from_counts(counts);
    assert!((stats.percentage(25) - 25.0).abs() < 1e-12);
    assert!((stats.percentage(75) - 75.0).abs() < 1e-12);
}
