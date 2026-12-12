extern crate alloc;

use alloc::collections::BTreeMap;

use anki::Flag;
use jiff::civil::Date;
use store::Store;

use crate::error::Error;
use crate::progress_file::{read_flag, read_mastered};

#[derive(Clone, Debug)]
pub(crate) struct RepoProgress {
	pub flag: BTreeMap<String, Flag>,
	pub mastered: Option<Date>,
	pub text: Option<String>,
}

pub(crate) fn progress_path(id: &str) -> String {
	format!("{id}/progress.toml")
}

pub(crate) fn load_progress(
	store: &Store,
	id: &str,
	card_list: &[&str],
) -> Result<RepoProgress, Error> {
	let path = progress_path(id);
	let text = store.read_text(&path)?;
	let mastered =
		read_mastered(text.as_deref(), card_list).map_err(|error| locate(error, &path))?;
	let flag = read_flag(text.as_deref(), card_list).map_err(|error| locate(error, &path))?;
	Ok(RepoProgress {
		flag,
		mastered,
		text,
	})
}

pub(crate) fn locate(error: Error, path: &str) -> Error {
	let Error::Parse {
		file: _file,
		message,
	} = error
	else {
		return error;
	};
	Error::Parse {
		file: path.to_owned(),
		message,
	}
}
