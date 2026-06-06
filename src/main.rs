use std::env;
use std::fs::File;
use std::io::BufReader;
use std::process::ExitCode;

use bfreq::{count_reader, format_byte, parse_args, ByteStats};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let config = parse_args(args)?;
    let file = File::open(&config.path)
        .map_err(|err| format!("cannot open {}: {err}", config.path))?;
    let reader = BufReader::new(file);
    let counts = count_reader(reader)
        .map_err(|err| format!("cannot read {}: {err}", config.path))?;
    let stats = ByteStats::from_counts(counts);
    println!("file: {}", config.path);
    println!("bytes: {}", stats.total);
    println!("entropy: {:.4} bits/byte", stats.entropy_bits_per_byte());
    println!();
    println!("{:<6} {:>12} {:>9}", "byte", "count", "percent");
    for (byte, count) in stats.top(config.top) {
        println!(
            "{:<6} {:>12} {:>8.2}%",
            format_byte(byte),
            count,
            stats.percentage(count)
        );
    }
    Ok(())
}
