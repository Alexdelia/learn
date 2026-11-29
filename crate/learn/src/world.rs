use std::path::PathBuf;

use anki::Collection;
use clock::Clock;
use process::Runner;
use transport::Transport;

pub(crate) struct World<'world> {
	pub clock: &'world dyn Clock,
	pub collection: &'world dyn Collection,
	pub root: PathBuf,
	pub runner: &'world dyn Runner,
	pub transport: &'world dyn Transport,
}
