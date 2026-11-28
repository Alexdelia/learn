use core::fmt::Display;
use core::str::FromStr;

use item::Kind;
use jiff::civil::Date;

use crate::error::Error;
use crate::period::Period;
use crate::ranking::Ranked;

const HEADER: [&str; 6] = ["id", "kind", "views", "rank", "first", "last"];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RankFile {
	pub period: Period,
	pub ranked: Vec<Ranked>,
}

impl RankFile {
	#[must_use]
	pub fn get(&self, id: &str) -> Option<&Ranked> {
		self.ranked.iter().find(|ranked| ranked.id == id)
	}

	#[must_use]
	pub fn total(&self, kind: Kind) -> u16 {
		let count = self
			.ranked
			.iter()
			.filter(|ranked| ranked.kind == kind)
			.count();
		u16::try_from(count).unwrap_or(u16::MAX)
	}
}

pub fn parse(text: &str) -> Result<RankFile, Error> {
	let row_list = tsv::parse(text, &HEADER).map_err(|error| Error::parse(&error))?;
	let mut period = None;
	let mut ranked = Vec::new();
	for (index, row) in row_list.into_iter().enumerate() {
		let line = index.saturating_add(2);
		let (row_ranked, row_period) =
			parse_row(row).map_err(|message| Error::parse(&format!("line {line}: {message}")))?;
		if period.is_some_and(|known| known != row_period) {
			return Err(Error::parse(&format!("line {line}: period differs")));
		}
		period = Some(row_period);
		ranked.push(row_ranked);
	}
	period
		.map(|known| RankFile {
			period: known,
			ranked,
		})
		.ok_or_else(|| Error::parse(&"no row"))
}

pub fn render(file: &RankFile) -> Result<String, Error> {
	let row_list: Vec<Vec<String>> = file
		.ranked
		.iter()
		.map(|ranked| {
			vec![
				ranked.id.clone(),
				ranked.kind.to_string(),
				ranked.views.to_string(),
				ranked.rank.to_string(),
				file.period.first.to_string(),
				file.period.last.to_string(),
			]
		})
		.collect();
	tsv::render(&HEADER, &row_list).map_err(|error| Error::parse(&error))
}

fn cell<T>(text: &str, name: &str) -> Result<T, String>
where
	T: FromStr,
	T::Err: Display,
{
	text.parse().map_err(|error| format!("{name}: {error}"))
}

fn parse_row(row: Vec<String>) -> Result<(Ranked, Period), String> {
	let mut cell_iter = row.into_iter();
	let mut next = || cell_iter.next().unwrap_or_default();
	let id = next();
	let kind = cell(&next(), "kind")?;
	let views = cell(&next(), "views")?;
	let rank = cell(&next(), "rank")?;
	let first: Date = cell(&next(), "first")?;
	let last: Date = cell(&next(), "last")?;
	Ok((
		Ranked {
			id,
			kind,
			rank,
			views,
		},
		Period { first, last },
	))
}
