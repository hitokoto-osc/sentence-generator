use hitokoto_bundle_parser::{Expected, Limits, ParseError, SentenceDecoder};
use hitokoto_bundle_schema::v1::Sentence;
use napi::{Error, Result, bindgen_prelude::Buffer};
use napi_derive::napi;

fn error(e: ParseError) -> Error {
    Error::from_reason(format!("{e:?}"))
}

#[napi]
pub struct Decoder {
    inner: Option<SentenceDecoder>,
}

#[napi]
impl Decoder {
    #[napi(constructor)]
    pub fn new(limit: u32, key: Option<String>) -> Result<Self> {
        let limits = Limits {
            max_element_bytes: limit as usize,
            ..Limits::default()
        };
        Ok(Self {
            inner: Some(
                SentenceDecoder::try_new("chunk", limits, Expected::default(), key)
                    .map_err(error)?,
            ),
        })
    }
    #[napi]
    pub fn push_obj(&mut self, chunk: Buffer) -> Result<serde_json::Value> {
        serde_json::to_value(self.rows(&chunk)?).map_err(|e| Error::from_reason(e.to_string()))
    }
    #[napi]
    pub fn push_json(&mut self, chunk: Buffer) -> Result<String> {
        serde_json::to_string(&self.rows(&chunk)?).map_err(|e| Error::from_reason(e.to_string()))
    }
    #[napi]
    pub fn finish(&mut self) -> Result<()> {
        self.inner
            .take()
            .ok_or_else(|| Error::from_reason("finished"))?
            .finish()
            .map_err(error)?;
        Ok(())
    }
}
impl Decoder {
    fn rows(&mut self, mut bytes: &[u8]) -> Result<Vec<Sentence>> {
        let inner = self
            .inner
            .as_mut()
            .ok_or_else(|| Error::from_reason("finished"))?;
        let mut rows = Vec::new();
        while !bytes.is_empty() {
            if let Some(row) = inner.next_element(&mut bytes).map_err(error)? {
                rows.push(row);
            }
        }
        Ok(rows)
    }
}

#[cfg(feature = "rust-http")]
mod rust_http {
    use super::*;
    use futures_util::StreamExt;
    use hitokoto_bundle_parser::{
        Bundle, OpenOptions, SentenceStream,
        source::{HttpBody, HttpOptions, HttpSource},
    };
    #[napi]
    pub struct RustHttpDecoder {
        stream: tokio::sync::Mutex<SentenceStream<HttpBody>>,
    }
    #[napi]
    impl RustHttpDecoder {
        #[napi]
        pub async fn next_json(&self) -> Result<String> {
            let mut stream = self.stream.lock().await;
            let mut rows = Vec::new();
            for _ in 0..64 {
                match stream.next().await {
                    Some(row) => rows.push(row.map_err(error)?),
                    None => break,
                }
            }
            serde_json::to_string(&rows).map_err(|e| Error::from_reason(e.to_string()))
        }
    }
    #[napi]
    pub struct RustHttpBundle {
        bundle: Bundle<HttpSource>,
    }
    #[napi]
    impl RustHttpBundle {
        #[napi]
        pub fn keys(&self) -> Vec<String> {
            self.bundle
                .version()
                .sentences
                .iter()
                .map(|r| r.key.clone())
                .collect()
        }
        #[napi]
        pub async fn sentences(&self, key: String) -> Result<RustHttpDecoder> {
            Ok(RustHttpDecoder {
                stream: tokio::sync::Mutex::new(self.bundle.sentences(&key).await.map_err(error)?),
            })
        }
    }
    #[napi]
    pub async fn open_http(index: String) -> Result<RustHttpBundle> {
        let url = url::Url::parse(&index).map_err(|e| Error::from_reason(e.to_string()))?;
        let source = HttpSource::try_new(url, None, HttpOptions::default()).map_err(error)?;
        let bundle = Bundle::open(source, OpenOptions::default())
            .await
            .map_err(error)?;
        Ok(RustHttpBundle { bundle })
    }
}
