use core::fmt::Debug;

use crate::error::Error;

pub(crate) fn error_text<T>(result: Result<T, Error>) -> String
where
	T: Debug,
{
	result.unwrap_err().to_string()
}
