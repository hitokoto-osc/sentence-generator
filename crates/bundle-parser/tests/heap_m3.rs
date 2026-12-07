#![cfg(feature = "fs")]
#[global_allocator]
static ALLOCATOR: dhat::Alloc = dhat::Alloc;
use futures_util::StreamExt as _;
use hitokoto_bundle_parser::{Bundle, OpenOptions, source::FsSource};
use std::fs;

#[tokio::test]
async fn index_and_async_file_peaks() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("version.json"),
        include_bytes!("../../bundle-schema/tests/fixtures/version.json"),
    )
    .unwrap();
    fs::create_dir(dir.path().join("sentences")).unwrap();
    fs::write(
        dir.path().join("sentences/d.json"),
        include_bytes!("fixtures/d.json"),
    )
    .unwrap();
    let source = FsSource::new(dir.path());
    let profiler = dhat::Profiler::builder().testing().build();
    let bundle = Bundle::open(source, OpenOptions::default()).await.unwrap();
    let index_peak = dhat::HeapStats::get().max_bytes;
    drop(profiler);
    println!("M3: {index_peak} bytes");
    assert!(index_peak <= 32 * 1024);
    let profiler = dhat::Profiler::builder().testing().build();
    let mut stream = bundle.sentences("d").await.unwrap();
    let mut count = 0;
    let mut total = 0;
    while let Some(item) = stream.next().await {
        count += 1;
        total += item.unwrap().length as u64;
    }
    std::hint::black_box(total);
    assert_eq!(count, 2027);
    let peak = dhat::HeapStats::get().max_bytes;
    drop(stream);
    drop(profiler);
    println!("M1 (async fs): {peak} bytes");
    assert!(peak <= 64 * 1024);
    assert!(peak <= 1581086 / 10);
}
