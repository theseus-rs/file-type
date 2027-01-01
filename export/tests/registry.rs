use super::{BINARY, URL_ENV};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Output};
use std::thread;

fn run(url: &str) -> Output {
    let log = format!("{}_LOG", env!("CARGO_PKG_NAME").to_ascii_uppercase());
    Command::new(BINARY)
        .env(URL_ENV, url)
        .env(log, "info")
        .env("DRY_RUN", "true")
        .env("NO_PROXY", "127.0.0.1")
        .output()
        .unwrap()
}

pub(super) fn response(status: &str, body: &str) -> String {
    let length = body.len();
    format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}")
}

// Each registry export may make several requests, one per category.
pub(super) fn serve(
    base_path: &str,
    mut respond: impl FnMut(&str) -> String + Send + 'static,
) -> Output {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut request = BufReader::new(&stream).lines();
            let Some(first_line) = request.next() else {
                break;
            };
            let first_line = first_line.unwrap();
            let (path, _) = first_line
                .strip_prefix("GET ")
                .unwrap()
                .split_once(' ')
                .unwrap();
            assert!(path.starts_with('/'));
            for line in request {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            stream.write_all(respond(path).as_bytes()).unwrap();
        }
    });

    let output = run(&format!("http://{address}{base_path}"));
    // An empty connection lets the server stop even if the exporter failed early.
    drop(TcpStream::connect(address).unwrap());
    server.join().unwrap();
    output
}

fn serve_private_mirror(reply: String) -> Output {
    let output = serve("/files?key=private-query#private-fragment", move |path| {
        assert!(path.ends_with("?key=private-query"));
        reply.clone()
    });
    for stream in [&output.stdout, &output.stderr] {
        let log = String::from_utf8_lossy(stream);
        assert!(!log.contains("private-query"));
        assert!(!log.contains("private-fragment"));
    }
    output
}

pub(super) fn assert_export(body: &str) {
    let output = serve_private_mirror(response("200 OK", body));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("[dry-run] Writing"));
}

pub(super) fn assert_rejected(body: &str) {
    let output = serve_private_mirror(response("200 OK", body));
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Error:"));
}

pub(super) fn assert_http_error(output: &Output, code: &str) {
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains(code));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("[dry-run]"));
}

#[test]
fn test_http_errors() {
    for (code, status) in [("404", "404 Not Found"), ("503", "503 Service Unavailable")] {
        let output = serve_private_mirror(response(status, status));
        assert_http_error(&output, code);
    }
}

#[test]
fn test_request_errors() {
    assert!(!run("invalid URL").status.success());
    let invalid_response = serve_private_mirror("invalid HTTP response\r\n\r\n".to_owned());
    assert!(!invalid_response.status.success());
    let output = serve_private_mirror(
        "HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nincomplete".to_owned(),
    );
    assert!(!output.status.success());
}
