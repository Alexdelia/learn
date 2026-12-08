use crate::buffer::{OUTPUT, SLOT_LIST, slot_mut};

pub(crate) fn fill(slot: u32, bytes: &[u8]) {
	SLOT_LIST.with(|slot_list| {
		if let Some(content) = slot_mut(&mut slot_list.borrow_mut(), slot) {
			bytes.clone_into(content);
		}
	});
}

pub(crate) fn output_bytes() -> Vec<u8> {
	OUTPUT.with(|output| output.borrow().clone())
}
