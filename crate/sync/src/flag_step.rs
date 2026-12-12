extern crate alloc;

use alloc::collections::BTreeMap;

use anki::{CardInfo, Collection, Flag};

use crate::error::Error;
use crate::flag::{FlagMove, reconcile_flag};

pub(crate) fn settle_flag(
	collection: &dyn Collection,
	card_list: &[CardInfo],
	card_name_list: &[&str],
	repo: &BTreeMap<String, Flag>,
	seen: &BTreeMap<String, Flag>,
) -> Result<BTreeMap<String, Flag>, Error> {
	card_list
		.iter()
		.filter_map(|card| name_of(card, card_name_list).map(|name| (name, card)))
		.map(|(name, card)| {
			let written = settle_one(
				collection,
				card,
				repo.get(name).copied(),
				seen.get(name).copied(),
			)?;
			Ok(written.map(|flag| (name.to_owned(), flag)))
		})
		.filter_map(Result::transpose)
		.collect()
}

fn name_of<'name>(card: &CardInfo, card_name_list: &[&'name str]) -> Option<&'name str> {
	card_name_list
		.iter()
		.zip(0_u32..)
		.find(|&(_, ord)| ord == card.ord)
		.map(|(name, _)| *name)
}

fn settle_one(
	collection: &dyn Collection,
	card: &CardInfo,
	repo: Option<Flag>,
	seen: Option<Flag>,
) -> Result<Option<Flag>, Error> {
	match reconcile_flag(repo, card.flag, seen) {
		FlagMove::Keep => Ok(repo),
		FlagMove::Pull => Ok(card.flag),
		FlagMove::Push => {
			collection.set_card_flag(card.card_id, repo)?;
			Ok(repo)
		}
	}
}
