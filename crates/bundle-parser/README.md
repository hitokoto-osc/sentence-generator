# hitokoto-bundle-parser

Stream Hitokoto sentence bundles one row at a time. Use `SentenceIter` with
any `std::io::Read` source, or open a complete bundle with `Bundle::open`.

```toml
[dependencies]
hitokoto-bundle-parser = "0.1.0"
```

```rust
use hitokoto_bundle_parser::{Expected, Limits, SentenceIter};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "sentences/a.json";
    let file = std::fs::File::open(path)?;
    let rows = SentenceIter::try_new(file, path, Limits::default(), Expected::default(), None)?;
    let mut count = 0;
    for row in rows {
        row?;
        count += 1;
    }
    println!("{count} sentences");
    Ok(())
}
```

Read to the end before committing results. The parser checks trailing input
and any expected byte count or SHA-256 digest at completion.
`Expected::default()` supplies neither value.

- `fs` (default) enables the asynchronous `FsSource` for local directories.
- `http` enables `HttpSource` for remote bundles. Both sources enable `async`.
- Set `default-features = false` for synchronous parsing alone.
