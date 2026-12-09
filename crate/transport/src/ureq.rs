use ureq::http::Response;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Body};

use crate::error::Error;
use crate::transport::Transport;

const STATUS_ERROR_FLOOR: u16 = 400;
const BODY_BYTE_LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Ureq {
	agent: Agent,
}

impl Ureq {
	#[must_use]
	pub fn new(user_agent: &str) -> Self {
		let tls = TlsConfig::builder()
			.provider(TlsProvider::NativeTls)
			.root_certs(RootCerts::PlatformVerifier)
			.build();
		let agent = Agent::config_builder()
			.tls_config(tls)
			.user_agent(user_agent)
			.http_status_as_error(false)
			.build()
			.into();
		Self { agent }
	}
}

impl Transport for Ureq {
	fn get(&self, url: &str) -> Result<Vec<u8>, Error> {
		checked(url, self.agent.get(url).call())?
			.with_config()
			.limit(BODY_BYTE_LIMIT)
			.read_to_vec()
			.map_err(body_error(url))
	}

	fn post_json(&self, url: &str, body: &str) -> Result<String, Error> {
		let request = self
			.agent
			.post(url)
			.header("content-type", "application/json");
		checked(url, request.send(body))?
			.read_to_string()
			.map_err(body_error(url))
	}
}

fn checked(url: &str, result: Result<Response<Body>, ureq::Error>) -> Result<Body, Error> {
	let response = result.map_err(|error| Error::Unreachable {
		message: error.to_string(),
		url: url.to_owned(),
	})?;
	let code = response.status().as_u16();
	if code >= STATUS_ERROR_FLOOR {
		return Err(Error::Status {
			url: url.to_owned(),
			code,
		});
	}
	Ok(response.into_body())
}

fn body_error(url: &str) -> impl Fn(ureq::Error) -> Error {
	move |error| Error::Body {
		url: url.to_owned(),
		message: error.to_string(),
	}
}
