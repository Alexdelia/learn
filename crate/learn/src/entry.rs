use std::env::{args_os, current_dir};

use anki::Client;
use clock::SystemClock;
use process::{Pipe, SystemRunner};
use terminal::{Keyboard, Screen};
use transport::Ureq;

use crate::command::run;
use crate::error::Error;
use crate::world::World;

const USER_AGENT: &str = "learn/0.1 (personal flashcard tool)";
const BRIDGE_PROGRAM: &str = "python";
const BRIDGE_ARGUMENT_LIST: [&str; 2] = ["-m", "anki_bridge"];

pub(crate) fn main() -> Result<(), Error> {
	let root = current_dir().unwrap_or_default();
	let transport = Ureq::new(USER_AGENT);
	let bridge = Pipe::new(BRIDGE_PROGRAM, &BRIDGE_ARGUMENT_LIST, &root);
	let client = Client::new(&bridge);
	let world = World {
		account: &client,
		clock: &SystemClock,
		collection: &client,
		prompt: &Keyboard::default(),
		root,
		runner: &SystemRunner,
		transport: &transport,
	};
	run(args_os(), &world, &mut Screen)
}
