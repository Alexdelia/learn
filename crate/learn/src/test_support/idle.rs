use std::path::Path;

use jiff::civil::date;
use jiff::tz::TimeZone;
use test_support::{
	FakeAccount, FakeClock, FakeCollection, FakeDesktopFile, FakePrompt, FakeRunner, FakeTransport,
};

use crate::world::World;

pub(crate) struct Idle {
	account: FakeAccount,
	clock: FakeClock,
	collection: FakeCollection,
	desktop: FakeDesktopFile,
	prompt: FakePrompt,
	runner: FakeRunner,
	user_transport: FakeTransport,
}

impl Idle {
	pub(crate) fn new() -> Self {
		Self {
			account: FakeAccount::new(),
			clock: FakeClock::at(
				date(2026, 12, 9)
					.at(9, 0, 0, 0)
					.to_zoned_datetime(TimeZone::UTC)
					.unwrap(),
			),
			collection: FakeCollection::new(),
			desktop: FakeDesktopFile::new(),
			prompt: FakePrompt::new(&[], &[]),
			runner: FakeRunner::new(),
			user_transport: FakeTransport::new(),
		}
	}

	pub(crate) const fn user_transport(&self) -> &FakeTransport {
		&self.user_transport
	}

	pub(crate) fn world<'world>(
		&'world self,
		root: &Path,
		source_transport: &'world FakeTransport,
	) -> World<'world> {
		World {
			account: &self.account,
			clock: &self.clock,
			collection: &self.collection,
			desktop: &self.desktop,
			prompt: &self.prompt,
			root: root.to_path_buf(),
			runner: &self.runner,
			source_transport,
			transport: &self.user_transport,
		}
	}
}
