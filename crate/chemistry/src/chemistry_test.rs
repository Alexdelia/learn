use subject::{Subject as _, SubjectName};

use crate::chemistry::Chemistry;

#[test]
fn name_is_chemistry() {
	assert_eq!(
		Chemistry.name(),
		SubjectName {
			deck: "learn::chemistry",
			dir: "chemistry",
			model: "learn-chemistry",
		}
	);
}
