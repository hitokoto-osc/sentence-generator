use std::{pin::Pin, time::Duration};

use bytes::Bytes;
use futures_core::Stream;
use futures_util::StreamExt as _;
use reqwest::{Client, StatusCode, redirect::Policy};
use url::Url;

use crate::{
    ParseError,
    source::{Location, Source},
};

#[derive(Debug, Clone, Copy)]
pub struct HttpOptions {
    pub connect_timeout: Duration,
    pub read_timeout: Duration,
}
impl Default for HttpOptions {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(10),
            read_timeout: Duration::from_secs(30),
        }
    }
}

#[derive(Clone)]
pub struct HttpSource {
    client: Client,
    index: Url,
    files_base: Option<String>,
}
pub type HttpBody = Pin<Box<dyn Stream<Item = Result<Bytes, ParseError>> + Send>>;

fn validate(url: &Url) -> Result<(), ParseError> {
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.host_str().is_none()
    {
        return Err(ParseError::InvalidUrl);
    }
    Ok(())
}

fn label(url: &Url) -> String {
    let mut label = url.clone();
    label.set_query(None);
    label.set_fragment(None);
    label.to_string()
}
fn http_error(url: &Url, source: reqwest::Error) -> ParseError {
    ParseError::Http {
        url: label(url),
        source: source.without_url(),
    }
}

impl HttpSource {
    /// The optional base may contain `{bundle_version}` for immutable tags.
    /// Credentials embedded in any URL are rejected.
    pub fn try_new(
        index: Url,
        files_base: Option<String>,
        options: HttpOptions,
    ) -> Result<Self, ParseError> {
        validate(&index)?;
        if let Some(base) = &files_base {
            let parsed = Url::parse(&base.replace("{bundle_version}", "1.0.0"))
                .map_err(|_| ParseError::InvalidUrl)?;
            validate(&parsed)?;
        }
        let client = Client::builder()
            .connect_timeout(options.connect_timeout)
            .read_timeout(options.read_timeout)
            .gzip(true)
            .no_brotli()
            .no_deflate()
            .no_zstd()
            .redirect(Policy::custom(|attempt| {
                if attempt.previous().len() >= 10 || validate(attempt.url()).is_err() {
                    attempt.error("invalid redirect")
                } else {
                    attempt.follow()
                }
            }))
            .build()
            .map_err(|source| http_error(&index, source))?;
        Ok(Self {
            client,
            index,
            files_base,
        })
    }

    fn resolve(&self, location: Location<'_>) -> Result<Url, ParseError> {
        match location {
            Location::Index => Ok(self.index.clone()),
            Location::Record {
                path,
                bundle_version,
            } => {
                // Bundle::open validates the version before it enters the template.
                let mut base = if let Some(template) = &self.files_base {
                    let text = template.replace("{bundle_version}", bundle_version);
                    let mut url = Url::parse(&text).map_err(|_| ParseError::InvalidUrl)?;
                    if !url.path().ends_with('/') {
                        url.path_segments_mut()
                            .map_err(|_| ParseError::InvalidUrl)?
                            .push("");
                    }
                    url
                } else {
                    self.index.join("./").map_err(|_| ParseError::InvalidUrl)?
                };
                validate(&base)?;
                // Append literal path segments instead of Url::join: percent
                // escapes and ?/# in record paths must not become URL syntax.
                base.path_segments_mut()
                    .map_err(|_| ParseError::InvalidUrl)?
                    .pop_if_empty()
                    .extend(path.as_relative().split('/'));
                Ok(base)
            }
        }
    }
}
impl Source for HttpSource {
    type Body = HttpBody;
    async fn open(
        &self,
        location: Location<'_>,
        _chunk_size: usize,
    ) -> Result<Self::Body, ParseError> {
        let url = self.resolve(location)?;
        let response = self
            .client
            .get(url.clone())
            .header(reqwest::header::ACCEPT_ENCODING, "gzip")
            .send()
            .await
            .map_err(|source| http_error(&url, source))?;
        if response.status() != StatusCode::OK {
            return Err(ParseError::HttpStatus {
                url: label(&url),
                status: response.status().as_u16(),
            });
        }
        Ok(Box::pin(response.bytes_stream().map(move |result| {
            result.map_err(|source| http_error(&url, source))
        })))
    }
}
