use std::io::Write;

use chemistry::Chemistry;
use geography::{Geography, RankInput, rank_input};
use rank::{Entry, RankFile};
use store::Store;
use subject::Subject;

use crate::error::Error;
use crate::world::World;

pub(crate) fn rank_command(world: &World<'_>, out: &mut dyn Write) -> Result<(), Error> {
	let chemistry_store = subject_store(world, &Chemistry);
	let geography_store = subject_store(world, &Geography);
	let chemistry_entry_list = chemistry::rank_entry_list(&chemistry_store)?;
	let geography_input = rank_input(&geography_store)?;
	rank_chemistry(world, &chemistry_store, &chemistry_entry_list, out)?;
	rank_geography(world, &geography_store, geography_input, out)
}

fn rank_chemistry(
	world: &World<'_>,
	store: &Store,
	entry_list: &[Entry],
	out: &mut dyn Write,
) -> Result<(), Error> {
	let file = rank::refresh(store, entry_list, world.transport, world.clock, out)?;
	writeln!(
		out,
		"ranked {} elements, {} alloys over {}",
		file.total(&item::Kind::Element.to_string()),
		file.total(&item::Kind::Alloy.to_string()),
		period_text(&file),
	)?;
	Ok(())
}

fn rank_geography(
	world: &World<'_>,
	store: &Store,
	input: RankInput,
	out: &mut dyn Write,
) -> Result<(), Error> {
	let RankInput {
		entry_list,
		skipped_id_list,
	} = input;
	let file = if entry_list.is_empty() {
		None
	} else {
		Some(rank::refresh(
			store,
			&entry_list,
			world.transport,
			world.clock,
			out,
		)?)
	};
	write!(out, "{}", geography_report(file.as_ref(), &skipped_id_list))?;
	Ok(())
}

fn geography_report(file: Option<&RankFile>, skipped_id_list: &[String]) -> String {
	let ranked = file.map_or_else(
		|| "no geography entry has a wikipedia title\n".to_owned(),
		|found| {
			format!(
				"ranked {} countries, {} territories, {} movements over {}\n",
				found.total(&geography::Kind::Country.to_string()),
				found.total(&geography::Kind::Territory.to_string()),
				found.total(&geography::Kind::Movement.to_string()),
				period_text(found),
			)
		},
	);
	if skipped_id_list.is_empty() {
		ranked
	} else {
		format!(
			"{ranked}not ranked, no wikipedia title: {}\n",
			skipped_id_list.join(", ")
		)
	}
}

fn subject_store(world: &World<'_>, subject: &dyn Subject) -> Store {
	Store::new(world.root.join(subject.name().dir))
}

fn period_text(file: &RankFile) -> String {
	format!("{}..{}", file.period.first, file.period.last)
}
