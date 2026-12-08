#[cfg(feature = "fs")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use futures_util::StreamExt as _;
    use hitokoto_bundle_parser::{Bundle, OpenOptions, source::FsSource};
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: stream_dir <dir> [key]")?;
    let key = args.next().unwrap_or_else(|| "d".into());
    let bundle = Bundle::open(FsSource::new(dir), OpenOptions::default()).await?;
    let mut sentences = bundle.sentences(&key).await?;
    let mut count = 0;
    while let Some(sentence) = sentences.next().await {
        let _ = sentence?;
        count += 1;
    }
    println!("{}: {count} sentences", bundle.version().bundle_version);
    Ok(())
}
#[cfg(not(feature = "fs"))]
fn main() {}
