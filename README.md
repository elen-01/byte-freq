# byte-freq

Counts byte values in a binary file and reports Shannon entropy in bits per byte.

```sh
cargo run -- file.bin --top 16
```

The table lists the most frequent bytes as hexadecimal values with counts and percentages.
Use `--top 0` to print every byte value that appears.

Tests: `cargo test`.
