use crate::error::Error;

pub trait Account {
	fn login(&self, username: &str, password: &str) -> Result<(), Error>;
}
