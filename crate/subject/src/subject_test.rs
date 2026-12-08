use crate::subject::Subject;
use crate::subject_name::SubjectName;

struct Fake;

impl Subject for Fake {
	fn name(&self) -> SubjectName {
		SubjectName {
			deck: "learn::fake",
			dir: "fake",
			model: "learn-fake",
		}
	}
}

#[test]
fn name_is_reachable_through_trait_object() {
	let subject: &dyn Subject = &Fake;

	assert_eq!(subject.name().dir, "fake");
}
