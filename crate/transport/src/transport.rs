use crate::error::Error;

pub trait Transport {
	fn get(&self, url: &str) -> Result<Vec<u8>, Error>;
	fn post_json(&self, url: &str, body: &str) -> Result<String, Error>;
}
