use core::fmt;

use crate::endpoint::URL;

const FULL_SYNC_PREFIX: &str = "Sync status";
const NO_LOGIN_PREFIX: &str = "sync: auth not configured";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Anki(String),
	Decode(String),
	FullSyncNeeded,
	NotLoggedIn,
	Transport(transport::Error),
	Unreachable,
}

impl Error {
	pub(crate) fn decode(message: &impl fmt::Display) -> Self {
		Self::Decode(message.to_string())
	}

	pub(crate) fn from_transport(source: transport::Error) -> Self {
		if matches!(
			&source,
			transport::Error::Unreachable {
				message: _message,
				url: _url
			}
		) {
			Self::Unreachable
		} else {
			Self::Transport(source)
		}
	}

	pub(crate) fn of_sync(self) -> Self {
		match self {
			Self::Anki(message) => sync_failure(message),
			other @ (Self::Decode(_)
			| Self::FullSyncNeeded
			| Self::NotLoggedIn
			| Self::Transport(_)
			| Self::Unreachable) => other,
		}
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Anki(message) => write!(f, "Anki: {message}"),
			Self::Decode(message) => write!(f, "Anki reply: {message}"),
			Self::FullSyncNeeded => f.write_str(
				"Anki needs a one-way full sync: sync in Anki desktop by hand and pick the side to keep \
				 (Upload keeps desktop and overwrites AnkiWeb, Download keeps AnkiWeb and the phone and \
				 overwrites desktop; choose Upload only on a new or empty AnkiWeb account), then re-run",
			),
			Self::NotLoggedIn => f.write_str(
				"Anki is not logged in to AnkiWeb: log in to AnkiWeb in Anki desktop, then re-run",
			),
			Self::Transport(source) => write!(f, "{source}"),
			Self::Unreachable => {
				write!(
					f,
					"Anki not reachable at {URL}: start Anki from the dev shell"
				)
			}
		}
	}
}

fn sync_failure(message: String) -> Error {
	if message.starts_with(FULL_SYNC_PREFIX) {
		Error::FullSyncNeeded
	} else if message.starts_with(NO_LOGIN_PREFIX) {
		Error::NotLoggedIn
	} else {
		Error::Anki(message)
	}
}
