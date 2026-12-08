#[cfg(feature = "fs")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use futures_util::StreamExt as _;
    use hitokoto_bundle_parser::{Bundle, OpenOptions, source::FsSource};
    use sha2::{Digest, Sha256};
    let dir = std::env::args()
        .nth(1)
        .ok_or("usage: differential <D1 dir>")?;
    let bundle = Bundle::open(FsSource::new(dir), OpenOptions::default()).await?;
    let mut hash = Sha256::new();
    let mut count = 0;
    for record in &bundle.version().sentences {
        let mut stream = bundle.sentences(&record.key).await?;
        while let Some(row) = stream.next().await {
            hash.update(serde_json::to_vec(&row?)?);
            hash.update(b"\n");
            count += 1;
        }
    }
    assert_eq!(count, 11308);
    for byte in hash.finalize() {
        print!("{byte:02x}");
    }
    println!();
    Ok(())
}
#[cfg(not(feature = "fs"))]
fn main() {}
