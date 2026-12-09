use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::thread::{self, JoinHandle};

use crate::error::Error;
use crate::transport::Transport as _;
use crate::ureq::Ureq;

const HEADER_END: &[u8] = b"\r\n\r\n";

fn find_header_end(buffer: &[u8]) -> Option<usize> {
	buffer
		.windows(HEADER_END.len())
		.position(|window| window == HEADER_END)
}

fn content_length(header: &str) -> usize {
	header
		.lines()
		.find_map(|line| line.strip_prefix("content-length: "))
		.map_or(0, |value| value.trim().parse().unwrap())
}

fn is_complete(buffer: &[u8]) -> bool {
	find_header_end(buffer).is_some_and(|header_end| {
		let head = String::from_utf8_lossy(&buffer[..header_end]).to_lowercase();
		let body_start = header_end.saturating_add(HEADER_END.len());
		buffer.len() >= body_start.saturating_add(content_length(&head))
	})
}

fn read_request(stream: &mut TcpStream) -> String {
	let mut buffer = Vec::new();
	let mut chunk = [0_u8; 1024];
	while !is_complete(&buffer) {
		let count = stream.read(&mut chunk).unwrap();
		assert_ne!(
			count,
			0,
			"client closed before the request was complete: {}",
			String::from_utf8_lossy(&buffer)
		);
		buffer.extend_from_slice(&chunk[..count]);
	}
	String::from_utf8_lossy(&buffer).into_owned()
}

fn serve(response: &'static str) -> (String, JoinHandle<String>) {
	serve_byte_list(response.as_bytes().to_vec())
}

fn serve_byte_list(response: Vec<u8>) -> (String, JoinHandle<String>) {
	let listener = TcpListener::bind("127.0.0.1:0").unwrap();
	let url = format!("http://{}/path", listener.local_addr().unwrap());
	let handle = thread::spawn(move || {
		let (mut stream, _address) = listener.accept().unwrap();
		let request = read_request(&mut stream);
		stream.write_all(&response).unwrap();
		request
	});
	(url, handle)
}

fn client() -> Ureq {
	Ureq::new("learn/0.1 (test)")
}

#[test]
fn get_returns_body() {
	let (url, server) =
		serve("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi");

	let body = client().get(&url).unwrap();

	assert_eq!(body, b"hi");
	assert!(server.join().unwrap().starts_with("GET /path"));
}

#[test]
fn get_reads_body_larger_than_ureq_default_limit() {
	let size = 11 * 1024 * 1024;
	let mut response =
		format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n")
			.into_bytes();
	response.resize(response.len() + size, b'x');
	let (url, _server) = serve_byte_list(response);

	let body = client().get(&url).unwrap();

	assert_eq!(body.len(), size);
}

#[test]
fn get_404_is_status() {
	let (url, _server) =
		serve("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");

	let error = client().get(&url).unwrap_err();

	assert_eq!(error, Error::Status { url, code: 404 });
}

#[test]
fn post_json_sends_body() {
	let (url, server) =
		serve("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");

	let reply = client().post_json(&url, r#"{"a":1}"#).unwrap();

	let request = server.join().unwrap().to_lowercase();
	assert_eq!(reply, "ok");
	assert!(request.starts_with("post /path"));
	assert!(request.contains("content-type: application/json"));
	assert!(request.ends_with(r#"{"a":1}"#));
}

#[test]
fn post_json_404_is_status() {
	let (url, _server) =
		serve("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");

	let error = client().post_json(&url, "{}").unwrap_err();

	assert_eq!(error, Error::Status { url, code: 404 });
}

#[test]
fn sends_user_agent() {
	let (url, server) = serve("HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");

	drop(client().get(&url).unwrap());

	assert!(
		server
			.join()
			.unwrap()
			.to_lowercase()
			.contains("user-agent: learn/0.1")
	);
}

#[test]
fn truncated_body_is_body_error() {
	let (url, _server) =
		serve("HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\nhi");

	let error = client().get(&url).unwrap_err();

	assert!(error.to_string().starts_with(&format!("{url}: body:")));
}

#[test]
fn closed_port_is_unreachable() {
	let listener = TcpListener::bind("127.0.0.1:0").unwrap();
	let url = format!("http://{}/", listener.local_addr().unwrap());
	drop(listener);

	let error = client().get(&url).unwrap_err();

	let message = error
		.to_string()
		.strip_prefix(&format!("{url}: unreachable: "))
		.unwrap()
		.to_owned();
	assert!(message.contains("Connection refused"));
	assert_eq!(error, Error::Unreachable { message, url });
}

#[test]
fn error_display_names_url() {
	let url = "http://x/".to_owned();

	assert!(
		Error::Unreachable {
			url: url.clone(),
			message: "refused".to_owned()
		}
		.to_string()
		.contains(&url)
	);
	assert!(
		Error::Status {
			url: url.clone(),
			code: 418
		}
		.to_string()
		.contains("418")
	);
	assert!(
		Error::Body {
			url,
			message: "boom".to_owned()
		}
		.to_string()
		.contains("boom")
	);
}
