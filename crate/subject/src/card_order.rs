extern crate alloc;

use alloc::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CardOrder {
	ByCard(BTreeMap<(String, String), u32>),
	ByNote(BTreeMap<String, u32>),
}
