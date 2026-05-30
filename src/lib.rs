use std::io::{self, Read};

pub const BYTE_VALUES: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub path: String,
    pub top: usize,
}

impl Config {
    pub fn new(path: impl Into<String>, top: usize) -> Self {
        let top = if top == 0 {
            BYTE_VALUES
        } else {
            top.min(BYTE_VALUES)
        };
        Self { path: path.into(), top }
    }
}

#[derive(Debug, Clone)]
pub struct ByteStats {
    pub counts: [u64; BYTE_VALUES],
    pub total: u64,
}

impl ByteStats {
    pub fn from_counts(counts: [u64; BYTE_VALUES]) -> Self {
        let total = counts.iter().sum();
        Self { counts, total }
    }

    pub fn entropy_bits_per_byte(&self) -> f64 {
        if self.total == 0 {
            return 0.0;
        }
        let total = self.total as f64;
        self.counts
            .iter()
            .filter(|&&count| count > 0)
            .map(|&count| {
                let probability = count as f64 / total;
                -probability * probability.log2()
            })
            .sum()
    }

    pub fn top(&self, limit: usize) -> Vec<(u8, u64)> {
        let mut entries: Vec<(u8, u64)> = self
            .counts
            .iter()
            .enumerate()
            .filter_map(|(byte, &count)| {
                if count > 0 {
                    Some((byte as u8, count))
                } else {
                    None
                }
            })
            .collect();
        entries.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
        if limit == 0 || limit > entries.len() {
            entries
        } else {
            entries.truncate(limit);
            entries
        }
    }

    pub fn percentage(&self, count: u64) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            count as f64 * 100.0 / self.total as f64
        }
    }
}

pub fn count_reader<R: Read>(mut reader: R) -> io::Result<[u64; BYTE_VALUES]> {
    let mut counts = [0u64; BYTE_VALUES];
    let mut buffer = [0u8; 16 * 1024];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        for &byte in &buffer[..read] {
            counts[byte as usize] += 1;
        }
    }
    Ok(counts)
}

pub fn parse_args<I, S>(args: I) -> Result<Config, String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut iter = args.into_iter().map(|value| -> String { value.into() });
    let mut path: Option<String> = None;
    let mut top = 16usize;
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--top" => {
                let value = iter.next().ok_or_else(|| "--top needs a value".to_string())?;
                top = value
                    .parse::<usize>()
                    .map_err(|_| "--top must be a non-negative integer".to_string())?;
                if top == 0 {
                    top = BYTE_VALUES;
                }
            }
            "--help" | "-h" => return Err("usage: bfreq <file> [--top N]".to_string()),
            other if other.starts_with("--") => {
                return Err(format!("unknown option: {other}"));
            }
            other => {
                if path.is_some() {
                    return Err("only one input file is supported".to_string());
                }
                path = Some(other.to_string());
            }
        }
    }
    let path = path.ok_or_else(|| "missing input file".to_string())?;
    Ok(Config::new(path, top))
}

pub fn format_byte(byte: u8) -> String {
    format!("0x{byte:02x}")
}
