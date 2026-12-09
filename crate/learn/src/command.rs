use std::ffi::OsString;
use std::io::{self, Write};

use chemistry::Chemistry;
use clap::builder::RangedI64ValueParser;
use clap::{Parser, Subcommand};
use geography::Geography;
use item::{Kind, PictureKind, slot_range};
use store::Store;
use subject::Subject;

use crate::error::Error;
use crate::optimize_help::{OPTIMIZE_ABOUT, OPTIMIZE_LONG_ABOUT};
use crate::sync_help::{SYNC_ABOUT, SYNC_LONG_ABOUT};
use crate::world::World;

const SUBJECT_LIST: [&dyn Subject; 2] = [&Chemistry, &Geography];
const USERNAME_LABEL: &str = "AnkiWeb username: ";
const PASSWORD_LABEL: &str = "AnkiWeb password: ";

#[derive(Parser)]
#[command(name = "learn", about = "Personal learning material and its tools")]
struct Cli {
	#[command(subcommand)]
	command: Command,
}

#[derive(Subcommand)]
enum Command {
	#[command(about = "Fetch a Commons image and its attribution into a picture slot of an item")]
	Image {
		id: String,
		#[arg(value_parser = slot_parser())]
		slot: u8,
		kind: PictureKind,
		file: String,
	},
	#[command(
		about = "Log in to AnkiWeb once, for `learn sync` (keeps the sync key, never the password)"
	)]
	Login,
	#[command(about = OPTIMIZE_ABOUT, long_about = OPTIMIZE_LONG_ABOUT)]
	Optimize,
	#[command(about = "Refresh the fame rank from Wikipedia pageviews")]
	Rank,
	#[command(about = SYNC_ABOUT, long_about = SYNC_LONG_ABOUT)]
	Sync,
}

pub(crate) fn run<I>(argument_list: I, world: &World<'_>, out: &mut dyn Write) -> Result<(), Error>
where
	I: IntoIterator<Item = OsString>,
{
	match Cli::try_parse_from(argument_list) {
		Ok(cli) => match cli.command {
			Command::Image {
				id,
				slot,
				kind,
				file,
			} => image_command(&id, slot, kind, &file, world, out),
			Command::Login => login_command(world, out),
			Command::Optimize => sync_step_command(world, out, sync::optimize),
			Command::Rank => rank_command(world, out),
			Command::Sync => sync_step_command(world, out, sync::run),
		},
		Err(error) if error.use_stderr() => Err(Error::Command(error.to_string())),
		Err(error) => write!(out, "{error}").map_err(Error::from),
	}
}

fn slot_parser() -> RangedI64ValueParser<u8> {
	let range = slot_range();
	clap::value_parser!(u8).range(i64::from(*range.start())..=i64::from(*range.end()))
}

fn login_command(world: &World<'_>, out: &mut dyn Write) -> Result<(), Error> {
	let username = prompt_answer(world.prompt.ask(USERNAME_LABEL))?;
	let password = prompt_answer(world.prompt.ask_secret(PASSWORD_LABEL))?;
	world.account.login(&username, &password)?;
	writeln!(out, "logged in to AnkiWeb")?;
	Ok(())
}

fn prompt_answer(answer: io::Result<String>) -> Result<String, Error> {
	answer.map_err(|error| Error::LoginPrompt(error.to_string()))
}

fn chemistry_store(world: &World<'_>) -> Store {
	Store::new(world.root.join(Chemistry.name().dir))
}

fn item_store(world: &World<'_>, id: &str) -> Result<Store, Error> {
	for subject in SUBJECT_LIST {
		let store = Store::new(world.root.join(subject.name().dir));
		if store.item_id_list()?.iter().any(|found| found == id) {
			return Ok(store);
		}
	}
	Err(Error::Command(format!("no item {id} in any subject")))
}

fn rank_command(world: &World<'_>, out: &mut dyn Write) -> Result<(), Error> {
	let store = chemistry_store(world);
	let file = rank::refresh(&store, world.transport, world.clock, out)?;
	writeln!(
		out,
		"ranked {} elements, {} alloys over {}..{}",
		file.total(Kind::Element),
		file.total(Kind::Alloy),
		file.period.first,
		file.period.last,
	)?;
	Ok(())
}

fn image_command(
	id: &str,
	slot: u8,
	kind: PictureKind,
	title: &str,
	world: &World<'_>,
	out: &mut dyn Write,
) -> Result<(), Error> {
	let store = item_store(world, id)?;
	let fetched = picture::compact(picture::fetch(world.transport, title)?)?;
	let file = picture::save(&store, id, slot, kind, &fetched)?;
	writeln!(out, "saved {id}/{file} by {}", fetched.author)?;
	Ok(())
}

fn sync_step_command(
	world: &World<'_>,
	out: &mut dyn Write,
	step: fn(&sync::World<'_>) -> Result<sync::Synced, sync::Error>,
) -> Result<(), Error> {
	let setting_store = Store::new(world.root.clone());
	let synced = step(&sync::World {
		clock: world.clock,
		collection: world.collection,
		repo_root: &world.root,
		runner: world.runner,
		setting_store: &setting_store,
		subject_list: &SUBJECT_LIST,
	})?;
	write!(out, "{}", sync::render_report(&synced.report))?;
	Ok(synced.final_sync?)
}
