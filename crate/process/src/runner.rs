use std::io;
use std::path::Path;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct Output {
	pub stderr: String,
	pub stdout: String,
	pub success: bool,
}

pub trait Runner {
	fn run(&self, program: &str, argument_list: &[&str], directory: &Path) -> io::Result<Output>;
}

#[derive(Clone, Copy, Debug)]
pub struct SystemRunner;

impl Runner for SystemRunner {
	fn run(&self, program: &str, argument_list: &[&str], directory: &Path) -> io::Result<Output> {
		let output = Command::new(program)
			.args(argument_list)
			.current_dir(directory)
			.output()?;
		Ok(Output {
			success: output.status.success(),
			stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
			stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
		})
	}
}
