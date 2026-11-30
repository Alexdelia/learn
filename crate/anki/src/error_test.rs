use crate::bridge_command::BRIDGE_COMMAND;
use crate::error::Error;

#[test]
fn display_names_source_of_plain_variants() {
	assert_eq!(Error::Anki("m".to_owned()).to_string(), "Anki: m");
	assert_eq!(Error::Decode("m".to_owned()).to_string(), "Anki reply: m");
	assert_eq!(
		Error::Bridge("boom".to_owned()).to_string(),
		format!("Anki bridge ({BRIDGE_COMMAND}): boom")
	);
}

#[test]
fn not_logged_in_names_learn_login_and_keeps_text() {
	let message = Error::NotLoggedIn("no saved login".to_owned()).to_string();

	assert!(message.contains("run `learn login`"), "{message}");
	assert!(message.contains("no saved login"), "{message}");
}

#[test]
fn full_sync_needed_names_collection_file_and_keeps_text() {
	let message = Error::FullSyncNeeded("Sync status: full".to_owned()).to_string();

	for needle in [
		"Upload keeps desktop",
		"Download keeps AnkiWeb",
		"only on a new or empty AnkiWeb account",
		"delete only $XDG_DATA_HOME/learn/collection.anki2",
		"~/.local/share/learn/",
		"never collection.media or collection.media.db2",
		"pushes media deletions to AnkiWeb",
		"Sync status: full",
	] {
		assert!(message.contains(needle), "missing {needle}: {message}");
	}
}
