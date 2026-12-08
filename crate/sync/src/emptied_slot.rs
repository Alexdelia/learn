extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{CardInfo, NoteInfo};
use item::SLOT_LIST;

use crate::progress_step::Outcome;

pub(crate) fn emptied_slot_list(
	note_map: &BTreeMap<String, NoteInfo>,
	outcome_map: &BTreeMap<String, Outcome>,
	card_name_list: &[&str],
) -> Vec<(String, u8)> {
	outcome_map
		.iter()
		.filter_map(|(id, outcome)| note_map.get(id).map(|note| (id, note, &outcome.card_list)))
		.flat_map(|(id, note, card_list)| {
			SLOT_LIST
				.into_iter()
				.filter(|slot| is_emptied(note, card_list, *slot, card_name_list))
				.map(|slot| (id.clone(), slot))
		})
		.collect()
}

fn is_emptied(note: &NoteInfo, card_list: &[CardInfo], slot: u8, card_name_list: &[&str]) -> bool {
	let name = format!("picture_{slot}");
	has_card(card_list, &name, card_name_list) && note.field.get(&name).is_none_or(String::is_empty)
}

fn has_card(card_list: &[CardInfo], name: &str, card_name_list: &[&str]) -> bool {
	let ord = card_name_list
		.iter()
		.position(|card| *card == name)
		.and_then(|index| u32::try_from(index).ok());
	card_list.iter().any(|card| Some(card.ord) == ord)
}
