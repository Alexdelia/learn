extern crate alloc;

use alloc::collections::BTreeMap;
use core::fmt;

use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, Visitor};

use crate::card::{CardInfo, Review};
use crate::flag::Flag;
use crate::fsrs_fit::FsrsFit;
use crate::model::Template;
use crate::note::NoteInfo;

const NEW_CARD_TYPE: u8 = 0;

#[derive(Deserialize)]
struct WireField {
	value: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum WireOutcome {
	Changed,
	Declined,
	Unchanged,
}

#[derive(Deserialize)]
pub(crate) struct WireFit {
	pub outcome: WireOutcome,
	pub weight: Vec<f64>,
}

#[derive(Deserialize)]
pub(crate) struct WireNote {
	cards: Vec<u64>,
	fields: BTreeMap<String, WireField>,
	#[serde(rename = "modelName")]
	model_name: String,
	#[serde(rename = "mod")]
	modified: i64,
	#[serde(rename = "noteId")]
	note_id: u64,
	tags: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct WireCard {
	#[serde(rename = "cardId")]
	card_id: u64,
	due: i64,
	#[serde(default)]
	flag: u8,
	interval: i64,
	#[serde(rename = "type")]
	kind: u8,
	lapses: u32,
	note: u64,
	ord: u32,
}

#[derive(Deserialize)]
pub(crate) struct WireReview {
	ease: i64,
	id: i64,
	ivl: i64,
}

#[derive(Deserialize)]
pub(crate) struct WireStyling {
	pub css: String,
}

#[derive(Deserialize)]
pub(crate) struct WireTemplate {
	#[serde(rename = "Back")]
	back: String,
	#[serde(rename = "Front")]
	front: String,
}

pub(crate) struct WireTemplateList(pub Vec<(String, WireTemplate)>);

struct WireTemplateListVisitor;

impl<'de> Visitor<'de> for WireTemplateListVisitor {
	type Value = WireTemplateList;

	fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		formatter.write_str("an object of card templates")
	}

	fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
	where
		A: MapAccess<'de>,
	{
		let mut list = Vec::new();
		while let Some(entry) = map.next_entry::<String, WireTemplate>()? {
			list.push(entry);
		}
		Ok(WireTemplateList(list))
	}
}

impl<'de> Deserialize<'de> for WireTemplateList {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		deserializer.deserialize_map(WireTemplateListVisitor)
	}
}

impl WireTemplate {
	pub(crate) fn into_template(self, name: String) -> Template {
		Template {
			back: self.back,
			front: self.front,
			name,
		}
	}
}

impl From<WireFit> for FsrsFit {
	fn from(wire: WireFit) -> Self {
		match wire.outcome {
			WireOutcome::Changed => Self::Changed(wire.weight),
			WireOutcome::Declined => Self::Declined,
			WireOutcome::Unchanged => Self::Unchanged,
		}
	}
}

impl From<WireNote> for NoteInfo {
	fn from(wire: WireNote) -> Self {
		Self {
			note_id: wire.note_id,
			model_name: wire.model_name,
			tag_list: wire.tags,
			field: wire
				.fields
				.into_iter()
				.map(|(name, field)| (name, field.value))
				.collect(),
			modified: wire.modified,
			card_list: wire.cards,
		}
	}
}

impl From<WireCard> for CardInfo {
	fn from(wire: WireCard) -> Self {
		Self {
			card_id: wire.card_id,
			due: wire.due,
			flag: Flag::from_number(wire.flag),
			note_id: wire.note,
			ord: wire.ord,
			new: wire.kind == NEW_CARD_TYPE,
			interval: wire.interval,
			lapses: wire.lapses,
		}
	}
}

impl From<WireReview> for Review {
	fn from(wire: WireReview) -> Self {
		Self {
			ease: wire.ease,
			time_ms: wire.id,
			interval: wire.ivl,
		}
	}
}
