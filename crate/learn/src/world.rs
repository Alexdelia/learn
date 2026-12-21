use std::path::PathBuf;

use anki::{Account, Collection, DesktopFile};
use clock::Clock;
use process::Runner;
use terminal::Prompt;
use transport::Transport;

pub(crate) struct World<'world> {
	pub account: &'world dyn Account,
	pub clock: &'world dyn Clock,
	pub collection: &'world dyn Collection,
	pub desktop: &'world dyn DesktopFile,
	pub prompt: &'world dyn Prompt,
	pub root: PathBuf,
	pub runner: &'world dyn Runner,
	pub source_transport: &'world dyn Transport,
	pub transport: &'world dyn Transport,
}
