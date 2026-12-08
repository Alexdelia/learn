use std::path::Path;

use process::Runner;
use subject::SubjectName;

use crate::error::Error;

pub(crate) fn ensure_clean(
	runner: &dyn Runner,
	repo_root: &Path,
	name: &SubjectName,
) -> Result<(), Error> {
	let output = runner
		.run(
			"git",
			&[
				"status",
				"--porcelain",
				"--untracked-files=all",
				"--",
				name.dir,
				"anki",
			],
			repo_root,
		)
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
		Err(Error::Dirty(line_list))
	}
}
