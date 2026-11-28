use std::env::{args_os, current_dir};

use clock::SystemClock;
use terminal::Screen;
use transport::Ureq;

use crate::command::run;
use crate::error::Error;
use crate::world::World;

const USER_AGENT: &str = "learn/0.1 (personal flashcard tool)";

pub(crate) fn main() -> Result<(), Error> {
	let transport = Ureq::new(USER_AGENT);
	let world = World {
		clock: &SystemClock,
		root: current_dir().unwrap_or_default(),
		transport: &transport,
	};
	run(args_os(), &world, &mut Screen)
}
