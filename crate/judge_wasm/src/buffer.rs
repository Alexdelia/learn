use core::cell::{Cell, RefCell};
use core::ptr;

const SLOT_COUNT: usize = 3;

thread_local! {
	pub(crate) static SLOT_LIST: RefCell<[Vec<u8>; SLOT_COUNT]> =
		const { RefCell::new([Vec::new(), Vec::new(), Vec::new()]) };
	pub(crate) static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
	static OUTPUT_LEN: Cell<u32> = const { Cell::new(0) };
}

pub(crate) fn allocate(slot: u32, len: u32) -> *mut u8 {
	let size = usize::try_from(len).unwrap_or_default();
	SLOT_LIST.with(|slot_list| {
		slot_mut(&mut slot_list.borrow_mut(), slot).map_or(ptr::null_mut(), |content| {
			content.clear();
			content.resize(size, 0);
			content.as_mut_ptr()
		})
	})
}

pub(crate) fn set_output(bytes: &[u8]) {
	OUTPUT.with(|output| bytes.clone_into(&mut output.borrow_mut()));
	OUTPUT_LEN.set(u32::try_from(bytes.len()).unwrap_or(u32::MAX));
}

pub(crate) fn output_len() -> u32 {
	OUTPUT_LEN.get()
}

pub(crate) fn output_pointer() -> *const u8 {
	OUTPUT.with(|output| output.borrow().as_ptr())
}

pub(crate) fn slot_bytes(slot: u32) -> Vec<u8> {
	SLOT_LIST.with(|slot_list| {
		slot_mut(&mut slot_list.borrow_mut(), slot).map_or_default(|content| content.clone())
	})
}

pub(crate) fn slot_mut(slot_list: &mut [Vec<u8>; SLOT_COUNT], slot: u32) -> Option<&mut Vec<u8>> {
	slot_list.get_mut(usize::try_from(slot).unwrap_or(usize::MAX))
}
