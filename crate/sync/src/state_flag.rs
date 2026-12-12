extern crate alloc;

use alloc::collections::BTreeMap;

use anki::Flag;

pub(crate) fn parse_flag_cell(cell: &str) -> Result<BTreeMap<String, Flag>, String> {
	if cell.is_empty() {
		return Ok(BTreeMap::new());
	}
	cell.split(',').map(parse_pair).collect()
}

pub(crate) fn render_flag_cell(flag: &BTreeMap<String, Flag>) -> String {
	flag.iter()
		.map(|(card, color)| format!("{card}:{color}"))
		.collect::<Vec<_>>()
		.join(",")
}

fn parse_pair(pair: &str) -> Result<(String, Flag), String> {
	let (card, name) = pair
		.rsplit_once(':')
		.ok_or_else(|| format!("flag: pair without `:`: {pair}"))?;
	let color = Flag::from_name(name).ok_or_else(|| format!("flag: unknown color `{name}`"))?;
	Ok((card.to_owned(), color))
}
