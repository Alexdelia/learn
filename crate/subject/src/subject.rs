use crate::subject_name::SubjectName;

pub trait Subject {
	fn name(&self) -> SubjectName;
}
