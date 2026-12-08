use crate::buffer::{allocate, output_len, output_pointer, set_output, slot_bytes};
use crate::test_support::{fill, output_bytes};

#[test]
fn fill_replaces_slot_content() {
	fill(0, b"first");
	fill(0, b"second");

	assert_eq!(slot_bytes(0), b"second");
}

#[test]
fn slot_are_independent() {
	fill(0, b"typed");
	fill(1, b"expected");

	assert_eq!(slot_bytes(0), b"typed");
	assert_eq!(slot_bytes(1), b"expected");
}

#[test]
fn unknown_slot_reads_empty_and_ignores_fill() {
	fill(9, b"lost");

	assert_eq!(slot_bytes(9), Vec::<u8>::new());
}

#[test]
fn allocate_sizes_slot_and_points_at_it() {
	let pointer = allocate(2, 5);

	assert!(!pointer.is_null());
	assert_eq!(slot_bytes(2), vec![0; 5]);
	assert_eq!(allocate(2, 5), pointer);
}

#[test]
fn allocate_unknown_slot_is_null() {
	assert!(allocate(9, 5).is_null());
}

#[test]
fn output_holds_set_bytes_and_points_at_them() {
	set_output(b"green\t");

	assert_eq!(output_bytes(), b"green\t");
	assert_eq!(output_len(), 6);
	assert!(!output_pointer().is_null());
	assert_eq!(output_pointer(), output_pointer());
}
