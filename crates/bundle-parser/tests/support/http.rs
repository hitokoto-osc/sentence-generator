use std::{collections::HashMap, sync::Arc};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
};

#[derive(Clone)]
pub struct Reply {
    pub status: u16,
    pub body: Arc<[u8]>,
    pub encoding: Option<&'static str>,
    pub length: Option<usize>,
}
impl Reply {
    pub fn new(body: impl Into<Arc<[u8]>>) -> Self {
        Self {
            status: 200,
            body: body.into(),
            encoding: None,
            length: None,
        }
    }
}
pub struct Server {
    pub base: String,
    task: JoinHandle<()>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn respond(mut socket: TcpStream, routes: Arc<HashMap<String, Reply>>) {
    let mut request = [0u8; 4096];
    let mut n = 0;
    loop {
        let count = match socket.read(&mut request[n..]).await {
            Ok(n) => n,
            Err(_) => return,
        };
        if count == 0 {
            return;
        }
        n += count;
        if request[..n].windows(4).any(|v| v == b"\r\n\r\n") {
            break;
        }
        if n == request.len() {
            return;
        }
    }
    let text = std::str::from_utf8(&request[..n]).unwrap();
    let path = text
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    assert!(
        text.lines().any(|line| line
            .split_once(':')
            .is_some_and(|(key, value)| key.eq_ignore_ascii_case("accept-encoding")
                && value.trim() == "gzip"))
    );
    let missing = Reply {
        status: 404,
        body: Arc::from(&b""[..]),
        encoding: None,
        length: None,
    };
    let reply = routes.get(path).unwrap_or(&missing);
    let mut header = format!(
        "HTTP/1.1 {} Fixture\r\nContent-Length: {}\r\nConnection: close\r\n",
        reply.status,
        reply.length.unwrap_or(reply.body.len())
    );
    if let Some(encoding) = reply.encoding {
        header.push_str(&format!("Content-Encoding: {encoding}\r\n"));
    }
    header.push_str("\r\n");
    if socket.write_all(header.as_bytes()).await.is_err() {
        return;
    }
    for chunk in reply.body.chunks(16 * 1024) {
        if socket.write_all(chunk).await.is_err() {
            return;
        }
    }
    let _ = socket.shutdown().await;
}
pub async fn serve(routes: HashMap<String, Reply>) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let routes = Arc::new(routes);
    let task = tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            tokio::spawn(respond(socket, routes.clone()));
        }
    });
    Server { base, task }
}

pub fn gzip(data: &[u8]) -> Vec<u8> {
    use std::io::Write as _;
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}
