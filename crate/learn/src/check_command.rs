use std::io::Write;

use geography::{Geography, check_all};
use store::Store;
use subject::Subject as _;

use crate::error::Error;
use crate::world::World;

pub(crate) fn check_command(world: &World<'_>, out: &mut dyn Write) -> Result<(), Error> {
	let store = Store::new(world.root.join(Geography.name().dir));
	let mut problem_count: usize = 0;
	for (id, problem_list, warning_list) in check_all(&store)? {
		problem_count = problem_count.saturating_add(problem_list.len());
		for problem in problem_list {
			writeln!(out, "{id}: {problem}")?;
		}
		for warning in warning_list {
			writeln!(out, "{id}: warning: {warning}")?;
		}
	}
	if problem_count == 0 {
		Ok(())
	} else {
		Err(Error::Command(format!("{problem_count} problem(s) found")))
	}
}
