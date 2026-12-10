use core::fmt;
use core::time::Duration;

use crate::error::Error;
use crate::sleep::Sleep;
use crate::transport::Transport;

const FIRST_WAIT: Duration = Duration::from_secs(5);
const RETRYABLE_STATUS_LIST: [u16; 2] = [429, 503];
const RETRY_COUNT: usize = 4;

pub struct Retry<'inner> {
	inner: &'inner dyn Transport,
	sleeper: &'inner dyn Sleep,
}

impl<'inner> Retry<'inner> {
	fn attempt<T>(&self, call: impl Fn() -> Result<T, Error>) -> Result<T, Error> {
		let mut wait = FIRST_WAIT;
		for _ in 0..RETRY_COUNT {
			match call() {
				Err(Error::Status { code, url: _url }) if RETRYABLE_STATUS_LIST.contains(&code) => {
					self.sleeper.sleep(wait);
					wait = wait.saturating_mul(2);
				}
				other => return other,
			}
		}
		call()
	}

	#[must_use]
	pub fn new(inner: &'inner dyn Transport, sleeper: &'inner dyn Sleep) -> Self {
		Self { inner, sleeper }
	}
}

impl fmt::Debug for Retry<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Retry").finish_non_exhaustive()
	}
}

impl Transport for Retry<'_> {
	fn get(&self, url: &str) -> Result<Vec<u8>, Error> {
		self.attempt(|| self.inner.get(url))
	}

	fn post_json(&self, url: &str, body: &str) -> Result<String, Error> {
		self.attempt(|| self.inner.post_json(url, body))
	}
}
