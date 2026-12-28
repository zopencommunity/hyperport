// hyper_hello — first HTTP server on z/OS (hyper 1.x, HTTP/1.1).
//
// Serves "HELLO_FROM_ZOS" on 127.0.0.1:18080, then a raw std TCP client
// sends a GET and validates the response. Prints HYPER_SMOKE_DONE on pass.

use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use http_body_util::Full;
use hyper_util::rt::TokioIo;
use bytes::Bytes;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

type Resp = Response<Full<Bytes>>;

async fn hello(_req: Request<hyper::body::Incoming>) -> Result<Resp, std::convert::Infallible> {
    Ok(Response::new(Full::new(Bytes::from_static(b"HELLO_FROM_ZOS"))))
}

fn main() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:18080")
            .await
            .expect("bind");
        println!("hyper server listening on 127.0.0.1:18080");

        let server = tokio::spawn(async move {
            loop {
                let (stream, _) = match listener.accept().await {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                let io = TokioIo::new(stream);
                tokio::spawn(async move {
                    let svc = service_fn(hello);
                    let _ = http1::Builder::new()
                        .serve_connection(io, svc)
                        .await;
                });
            }
        });

        // give the server a moment, then raw HTTP client
        tokio::time::sleep(Duration::from_millis(500)).await;

        let mut c = TcpStream::connect("127.0.0.1:18080").expect("client connect");
        c.write_all(b"GET /index.html HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n\0")
            .expect("send");
        let mut buf = vec![0u8; 4096];
        let mut total = 0;
        loop {
            let n = c.read(&mut buf[total..]).expect("read");
            if n == 0 {
                break;
            }
            total += n;
            if total > 4000 {
                break;
            }
        }
        let resp = String::from_utf8_lossy(&buf[..total]).to_string();
        println!("--- client received {} bytes ---", total);
        println!("{}", resp);

        let ok_status = resp.starts_with("HTTP/1.1 200");
        let ok_body = resp.contains("HELLO_FROM_ZOS");
        // content-length should match body length (18 bytes)
        let ok_len = resp.contains("content-length: 18") || resp.contains("content-length:18");

        server.abort();
        if ok_status && ok_body {
            println!("HYPER_SMOKE_DONE status_200={} body_ok={} clen_ok={}", ok_status, ok_body, ok_len);
        } else {
            println!("HYPER_SMOKE_FAILED status_200={} body_ok={} clen_ok={}", ok_status, ok_body, ok_len);
            std::process::exit(1);
        }
    });
}
