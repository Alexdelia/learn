use std::env::{args_os, current_dir};

use anki::{BRIDGE_COMMAND, Client};
use clock::SystemClock;
use process::{Pipe, SystemRunner};
use terminal::{Keyboard, Screen};
use transport::{Retry, SystemSleep, Ureq};

use crate::command::run;
use crate::error::Error;
use crate::world::World;

pub(crate) const USER_AGENT: &str =
	"learn/0.1 (personal flashcard tool; https://github.com/Alexdelia/learn)";
pub(crate) const SOURCE_USER_AGENT: &str = "learn-geography/0.1";

pub(crate) fn main() -> Result<(), Error> {
	let root = current_dir().unwrap_or_default();
	let ureq = Ureq::new(USER_AGENT);
	let source_ureq = Ureq::new(SOURCE_USER_AGENT);
	let sleeper = SystemSleep;
	let transport = Retry::new(&ureq, &sleeper);
	let source_transport = Retry::new(&source_ureq, &sleeper);
	let bridge = Pipe::new(BRIDGE_COMMAND.program, &BRIDGE_COMMAND.argument_list, &root);
	let client = Client::new(&bridge);
	let world = World {
		account: &client,
		clock: &SystemClock,
		collection: &client,
		desktop: &client,
		prompt: &Keyboard::default(),
		root,
		runner: &SystemRunner,
		source_transport: &source_transport,
		transport: &transport,
	};
	run(args_os(), &world, &mut Screen)
}
