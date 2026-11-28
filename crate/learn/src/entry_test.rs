use crate::entry::main;

#[test]
fn main_fails_on_test_harness_arguments() {
	assert!(main().is_err());
}
