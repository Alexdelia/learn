use core::fmt;

use crate::bridge_command::BRIDGE_COMMAND;

const FULL_SYNC_PREFIX: &str = "Sync status";
const NO_LOGIN_PREFIX: &str = "sync: auth not configured";
const LINE_PREVIEW_LENGTH: usize = 200;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Anki(String),
	Bridge(String),
	Decode(String),
	FullSyncNeeded(String),
	NotLoggedIn(String),
}

impl Error {
	pub(crate) fn decode(message: &impl fmt::Display) -> Self {
		Self::Decode(message.to_string())
	}

	pub(crate) fn decode_line(message: &impl fmt::Display, line: &str) -> Self {
		let start: String = line.chars().take(LINE_PREVIEW_LENGTH).collect();
		Self::Decode(format!("{message}: {start}"))
	}

	pub(crate) fn of_sync(self) -> Self {
		match self {
			Self::Anki(message) => sync_failure(message),
			other @ (Self::Bridge(_)
			| Self::Decode(_)
			| Self::FullSyncNeeded(_)
			| Self::NotLoggedIn(_)) => other,
		}
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Anki(message) => write!(f, "Anki: {message}"),
			Self::Bridge(message) => write!(f, "Anki bridge ({BRIDGE_COMMAND}): {message}"),
			Self::Decode(message) => write!(f, "Anki reply: {message}"),
			Self::FullSyncNeeded(message) => write!(
				f,
				"AnkiWeb needs a one-way full sync: sync in Anki desktop by hand and pick the side \
				 to keep (Upload keeps desktop and overwrites AnkiWeb, Download keeps AnkiWeb and \
				 the phone and overwrites desktop; choose Upload only on a new or empty AnkiWeb \
				 account), then delete only $XDG_DATA_HOME/learn/collection.anki2 (default \
				 ~/.local/share/learn/), never collection.media or collection.media.db2 (a media \
				 folder deleted without its db pushes media deletions to AnkiWeb), then re-run \
				 (bridge: {message})"
			),
			Self::NotLoggedIn(message) => write!(
				f,
				"not logged in to AnkiWeb: run `learn login`, then re-run (bridge: {message})"
			),
		}
	}
}

fn sync_failure(message: String) -> Error {
	if message.starts_with(FULL_SYNC_PREFIX) {
		Error::FullSyncNeeded(message)
	} else if message.starts_with(NO_LOGIN_PREFIX) {
		Error::NotLoggedIn(message)
	} else {
		Error::Anki(message)
	}
}
