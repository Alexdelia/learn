use std::path::PathBuf;

use clock::Clock;
use transport::Transport;

pub(crate) struct World<'world> {
	pub clock: &'world dyn Clock,
	pub root: PathBuf,
	pub transport: &'world dyn Transport,
}
