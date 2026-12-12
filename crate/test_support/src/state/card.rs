use anki::{CardInfo, Flag, NoteInfo};

use crate::card_rule::makes_card;
use crate::state::State;
use crate::state::sequence::next_id;

pub(super) fn attach_cards(state: &mut State, info: &mut NoteInfo) {
	for (front, ord) in front_list(state, info).iter().zip(0_u32..) {
		if makes_card(front, &info.field) && !has_card(state, info, ord) {
			let card_id = next_id(state);
			let card = CardInfo {
				card_id,
				due: i64::try_from(card_id).unwrap_or_default(),
				flag: None,
				interval: 0,
				lapses: 0,
				new: true,
				note_id: info.note_id,
				ord,
			};
			state.card_map.extend([(card_id, card)]);
			info.card_list.push(card_id);
		}
	}
}

fn card_is_filled(state: &State, card: &CardInfo) -> bool {
	state.note_map.get(&card.note_id).is_some_and(|info| {
		front_list(state, info)
			.iter()
			.zip(0_u32..)
			.any(|(front, ord)| ord == card.ord && makes_card(front, &info.field))
	})
}

pub(crate) fn empty_cards(state: &mut State) {
	let empty_list: Vec<u64> = state
		.card_map
		.values()
		.filter(|card| !card_is_filled(state, card))
		.map(|card| card.card_id)
		.collect();
	state.card_map.retain(|card, _| !empty_list.contains(card));
	for info in state.note_map.values_mut() {
		info.card_list.retain(|card| !empty_list.contains(card));
	}
}

fn front_list(state: &State, info: &NoteInfo) -> Vec<String> {
	state
		.model_map
		.get(&info.model_name)
		.map_or_default(|model| {
			model
				.template_list
				.iter()
				.map(|template| template.front.clone())
				.collect()
		})
}

fn has_card(state: &State, info: &NoteInfo, ord: u32) -> bool {
	info.card_list.iter().any(|card| {
		state
			.card_map
			.get(card)
			.is_some_and(|found| found.ord == ord)
	})
}

pub(crate) fn set_card_flag(state: &mut State, card: u64, flag: Option<Flag>) {
	if let Some(info) = state.card_map.get_mut(&card) {
		info.flag = flag;
	}
}

pub(crate) fn set_new_position(state: &mut State, card: u64, position: u32) {
	state.position_map.extend([(card, position)]);
	if let Some(info) = state.card_map.get_mut(&card) {
		info.due = i64::from(position);
	}
}
