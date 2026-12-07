use std::{
    path::{Path, PathBuf},
    pin::Pin,
    task::{Context, Poll},
};

use bytes::Bytes;
use futures_core::Stream;
use tokio::{
    fs::File,
    io::{AsyncRead, ReadBuf},
};

use crate::{
    ParseError,
    source::{Location, Source},
};

#[derive(Debug, Clone)]
pub struct FsSource {
    root: PathBuf,
}
impl FsSource {
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_owned(),
        }
    }
}

pub struct FsBody {
    file: File,
    chunk_size: usize,
    bytes: Vec<u8>,
    location: String,
    done: bool,
}

impl Source for FsSource {
    type Body = FsBody;
    async fn open(
        &self,
        location: Location<'_>,
        chunk_size: usize,
    ) -> Result<Self::Body, ParseError> {
        let path = self.root.join(match location {
            Location::Index => "version.json",
            Location::Record { path, .. } => path.as_relative(),
        });
        let location = path.display().to_string();
        let file = File::open(&path).await.map_err(|source| ParseError::Io {
            location: location.clone(),
            source,
        })?;
        Ok(FsBody {
            file,
            chunk_size,
            bytes: Vec::new(),
            location,
            done: false,
        })
    }
}
impl Stream for FsBody {
    type Item = Result<Bytes, ParseError>;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = &mut *self;
        if this.done {
            return Poll::Ready(None);
        }
        if this.bytes.is_empty() {
            this.bytes.resize(this.chunk_size, 0);
        }
        let mut buf = ReadBuf::new(&mut this.bytes);
        match Pin::new(&mut this.file).poll_read(cx, &mut buf) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Err(source)) => {
                this.done = true;
                Poll::Ready(Some(Err(ParseError::Io {
                    location: this.location.clone(),
                    source,
                })))
            }
            Poll::Ready(Ok(())) => {
                let n = buf.filled().len();
                if n == 0 {
                    this.done = true;
                    return Poll::Ready(None);
                }
                this.bytes.truncate(n);
                Poll::Ready(Some(Ok(Bytes::from(std::mem::take(&mut this.bytes)))))
            }
        }
    }
}
