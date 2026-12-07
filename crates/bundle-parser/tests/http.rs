#![cfg(feature = "http")]
#[path = "support/http.rs"]
mod http;
use futures_util::StreamExt as _;
use hitokoto_bundle_parser::{
    Bundle, Expected, Limits, OpenOptions, ParseError,
    source::{HttpOptions, HttpSource},
};
use http::{Reply, gzip, serve};
use std::collections::HashMap;

const VERSION: &[u8] = include_bytes!("../../bundle-schema/tests/fixtures/version.json");
const CATEGORIES: &[u8] = include_bytes!("../../bundle-schema/tests/fixtures/categories.json");
const D: &[u8] = include_bytes!("fixtures/d.json");
fn source(base: &str) -> HttpSource {
    HttpSource::try_new(
        format!("{base}/fresh/version.json").parse().unwrap(),
        Some(format!("{base}/fixed/v{{bundle_version}}/")),
        HttpOptions::default(),
    )
    .unwrap()
}
fn routes(reply: Reply) -> HashMap<String, Reply> {
    let version: hitokoto_bundle_schema::v1::VersionData = serde_json::from_slice(VERSION).unwrap();
    let prefix = format!("/fixed/v{}", version.bundle_version);
    HashMap::from([
        ("/fresh/version.json".into(), Reply::new(VERSION)),
        (format!("{prefix}/categories.json"), Reply::new(CATEGORIES)),
        (format!("{prefix}/sentences/d.json"), reply),
    ])
}
#[tokio::test]
async fn fixed_version_identity_and_gzip() {
    for encoded in [false, true] {
        let reply = if encoded {
            Reply {
                encoding: Some("gzip"),
                ..Reply::new(gzip(D))
            }
        } else {
            Reply::new(D)
        };
        let server = serve(routes(reply)).await;
        let bundle = Bundle::open(source(&server.base), OpenOptions::default())
            .await
            .unwrap();
        assert_eq!(bundle.categories().await.unwrap().len(), 12);
        assert!(matches!(
            bundle.sentences("missing").await,
            Err(ParseError::UnknownCategory { .. })
        ));
        let mut stream = bundle
            .sentences_with_expected(
                "d",
                Expected {
                    sha256: Some("sEBYD/8PoLgZ4GiFCc6OTMT6+UVwuZ/4DGMBhEt1el8=".into()),
                    size: Some(D.len() as u64),
                },
            )
            .await
            .unwrap();
        let mut count = 0;
        while let Some(sentence) = stream.next().await {
            assert_eq!(sentence.unwrap().r#type, "d");
            count += 1;
        }
        assert_eq!(count, 2027);
        assert_eq!(stream.summary().unwrap().size, D.len() as u64);
    }
}
#[tokio::test]
async fn http_status_and_transport_errors() {
    for status in [404, 500] {
        let server = serve(routes(Reply {
            status,
            ..Reply::new(&b""[..])
        }))
        .await;
        let bundle = Bundle::open(source(&server.base), OpenOptions::default())
            .await
            .unwrap();
        assert!(
            matches!(bundle.sentences("d").await,Err(ParseError::HttpStatus{status:actual,..}) if actual==status)
        );
    }
    for reply in [
        Reply {
            length: Some(D.len() + 10),
            ..Reply::new(D)
        },
        Reply {
            encoding: Some("gzip"),
            ..Reply::new(&b"not a gzip payload"[..])
        },
    ] {
        let server = serve(routes(reply)).await;
        let bundle = Bundle::open(source(&server.base), OpenOptions::default())
            .await
            .unwrap();
        let mut stream = bundle.sentences("d").await.unwrap();
        let mut failed = false;
        while let Some(item) = stream.next().await {
            if let Err(error) = item {
                assert!(matches!(error, ParseError::Http { .. }), "{error:?}");
                failed = true;
                break;
            }
        }
        assert!(failed);
        assert!(stream.next().await.is_none());
    }
}
#[tokio::test]
async fn invalid_index_rejected_before_records() {
    for (field, value) in [
        ("protocol_version", "2.0.0"),
        ("bundle_version", "../escape"),
    ] {
        let mut version: serde_json::Value = serde_json::from_slice(VERSION).unwrap();
        version[field] = value.into();
        let server = serve(HashMap::from([(
            "/fresh/version.json".into(),
            Reply::new(serde_json::to_vec(&version).unwrap()),
        )]))
        .await;
        let result = Bundle::open(source(&server.base), OpenOptions::default()).await;
        if field == "protocol_version" {
            assert!(matches!(
                result,
                Err(ParseError::UnsupportedProtocol { .. })
            ));
        } else {
            assert!(matches!(
                result,
                Err(ParseError::InvalidBundleVersion { .. })
            ));
        }
    }
    let mut version: serde_json::Value = serde_json::from_slice(VERSION).unwrap();
    version["sentences"][0]["path"] = "../escape".into();
    let server = serve(HashMap::from([(
        "/fresh/version.json".into(),
        Reply::new(serde_json::to_vec(&version).unwrap()),
    )]))
    .await;
    assert!(matches!(
        Bundle::open(source(&server.base), OpenOptions::default()).await,
        Err(ParseError::InvalidRecordPath { .. })
    ));
    let server = serve(routes(Reply::new(D))).await;
    assert!(matches!(
        Bundle::open(
            source(&server.base),
            OpenOptions {
                limits: Limits {
                    max_index_bytes: 64,
                    ..Limits::default()
                }
            }
        )
        .await,
        Err(ParseError::IndexTooLarge { .. })
    ));
    assert!(matches!(
        HttpSource::try_new(
            "http://user:password@localhost/version.json"
                .parse()
                .unwrap(),
            None,
            HttpOptions::default()
        ),
        Err(ParseError::InvalidUrl)
    ));
}
