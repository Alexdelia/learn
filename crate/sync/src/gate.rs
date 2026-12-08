use core::iter;
use std::path::Path;

use process::Runner;
use subject::SubjectName;

use crate::error::Error;

const ANKI_DIR: &str = "anki";
const STATUS_ARGUMENT_LIST: [&str; 4] = ["status", "--porcelain", "--untracked-files=all", "--"];

pub(crate) fn ensure_clean(
	runner: &dyn Runner,
	repo_root: &Path,
	name_list: &[SubjectName],
) -> Result<(), Error> {
	let dir_list: Vec<&str> = name_list
		.iter()
		.map(|name| name.dir)
		.chain(iter::once(ANKI_DIR))
		.collect();
	let argument_list: Vec<&str> = STATUS_ARGUMENT_LIST
		.into_iter()
		.chain(dir_list.iter().copied())
		.collect();
	let output = runner
		.run("git", &argument_list, repo_root)
		.map_err(|error| Error::Git(error.to_string()))?;
	if !output.success {
		let detail = output.stderr.trim();
		let message = if detail.is_empty() {
			"git status failed"
		} else {
			detail
		};
		return Err(Error::Git(message.to_owned()));
	}
	let line_list: Vec<String> = output.stdout.lines().map(str::to_owned).collect();
	if line_list.is_empty() {
		Ok(())
	} else {
		Err(Error::Dirty {
			dir_list: dir_list.iter().map(|dir| (*dir).to_owned()).collect(),
			line_list,
		})
	}
}
