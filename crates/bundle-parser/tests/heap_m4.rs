#![cfg(feature = "http")]
#[global_allocator]
static ALLOCATOR: dhat::Alloc = dhat::Alloc;
#[path = "support/heap.rs"]
#[allow(dead_code, reason = "shared independent heap probes")]
mod heap;
#[path = "support/http.rs"]
mod http;
use futures_util::StreamExt as _;
use hitokoto_bundle_parser::{
    Bundle, Expected, Limits, OpenOptions, SentenceIter,
    source::{HttpOptions, HttpSource},
};
use http::{Reply, gzip, serve};
use std::{
    collections::HashMap,
    io::{Read as _, Write as _},
};

const VERSION: &[u8] = include_bytes!("../../bundle-schema/tests/fixtures/version.json");
const D: &[u8] = include_bytes!("fixtures/d.json");

async fn measure(bytes: &[u8], compressed: bool, count: usize) -> usize {
    let reply = if compressed {
        Reply {
            encoding: Some("gzip"),
            ..Reply::new(gzip(bytes))
        }
    } else {
        Reply::new(bytes)
    };
    let index: hitokoto_bundle_schema::v1::VersionData = serde_json::from_slice(VERSION).unwrap();
    let server = serve(HashMap::from([
        ("/version.json".into(), Reply::new(VERSION)),
        (
            format!("/fixed/v{}/sentences/d.json", index.bundle_version),
            reply,
        ),
    ]))
    .await;
    let source = HttpSource::try_new(
        format!("{}/version.json", server.base).parse().unwrap(),
        Some(format!("{}/fixed/v{{bundle_version}}/", server.base)),
        HttpOptions::default(),
    )
    .unwrap();
    let bundle = Bundle::open(source, OpenOptions::default()).await.unwrap();
    let profiler = dhat::Profiler::builder().testing().build();
    let mut stream = bundle.sentences("d").await.unwrap();
    let mut n = 0;
    let mut length = 0;
    while let Some(item) = stream.next().await {
        n += 1;
        length += item.unwrap().length as u64;
    }
    std::hint::black_box(length);
    assert_eq!(n, count);
    let peak = dhat::HeapStats::get().max_bytes;
    drop(stream);
    drop(profiler);
    peak
}
fn local_decode<R: std::io::Read>(make: impl FnOnce() -> R) -> usize {
    let profiler = dhat::Profiler::builder().testing().build();
    let count = SentenceIter::try_new(
        make(),
        "compressed",
        Limits::default(),
        Expected::default(),
        None,
    )
    .unwrap()
    .inspect(|s| {
        assert!(s.is_ok());
    })
    .count();
    assert_eq!(count, 2027);
    let peak = dhat::HeapStats::get().max_bytes;
    drop(profiler);
    peak
}
#[tokio::test]
async fn http_peak_identity_gzip_and_brotli_information() {
    let mut synthetic = Vec::new();
    heap::Repeated::new(include_bytes!("fixtures/synthetic-row.json"), 40_000)
        .read_to_end(&mut synthetic)
        .unwrap();
    for compressed in [false, true] {
        let small = measure(D, compressed, 2027).await;
        let large = measure(&synthetic, compressed, 40_000).await;
        println!(
            "M4 compressed={compressed}: d={small}B, synthetic={large}B, delta={}B",
            small.abs_diff(large)
        );
        let (peak_kib, delta_kib) = if compressed { (640, 384) } else { (1280, 832) };
        assert!(small <= peak_kib * 1024 && large <= peak_kib * 1024);
        assert!(small.abs_diff(large) <= delta_kib * 1024);
    }
    let gz = gzip(D);
    let mut br = Vec::new();
    {
        let mut encoder = brotli::CompressorWriter::new(&mut br, 16 * 1024, 5, 22);
        encoder.write_all(D).unwrap();
    }
    let gzip_peak = local_decode(|| flate2::read::GzDecoder::new(gz.as_slice()));
    let br_peak = local_decode(|| brotli::Decompressor::new(br.as_slice(), 16 * 1024));
    println!("D9 direct streaming decoder: gzip {gzip_peak}B, br {br_peak}B (lgwin=22)");
}
