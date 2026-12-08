use subject::{Subject, SubjectName};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Chemistry;

impl Subject for Chemistry {
	fn name(&self) -> SubjectName {
		SubjectName {
			deck: "learn::chemistry",
			dir: "chemistry",
			model: "learn-chemistry",
		}
	}
}
