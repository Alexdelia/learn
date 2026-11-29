use std::env::{args_os, current_dir};

use anki::Client;
use clock::SystemClock;
use process::SystemRunner;
use terminal::Screen;
use transport::Ureq;

use crate::command::run;
use crate::error::Error;
use crate::world::World;

const USER_AGENT: &str = "learn/0.1 (personal flashcard tool)";

pub(crate) fn main() -> Result<(), Error> {
	let transport = Ureq::new(USER_AGENT);
	let collection = Client::new(&transport);
	let world = World {
		clock: &SystemClock,
		collection: &collection,
		root: current_dir().unwrap_or_default(),
		runner: &SystemRunner,
		transport: &transport,
	};
	run(args_os(), &world, &mut Screen)
}
