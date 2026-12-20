mod base;
#[cfg(test)]
mod base_test;
mod error;
#[cfg(test)]
mod error_test;
mod file;
#[cfg(test)]
mod file_test;
mod marker;
#[cfg(test)]
mod marker_test;
mod merge;
#[cfg(test)]
mod merge_test;
mod repo_first;
#[cfg(test)]
mod repo_first_test;
mod same_meaning;
#[cfg(test)]
mod same_meaning_test;
mod section;
#[cfg(test)]
mod test_support;
mod toml_value;
#[cfg(test)]
mod toml_value_test;
mod writable;
#[cfg(test)]
mod writable_test;

pub use base::{Base, load_base, save_base};
pub use error::Error;
pub use file::{load_repo, write_repo};
pub use merge::{Merged, first_run, merge};
pub use repo_first::repo_first;
pub use same_meaning::same_meaning;
pub use section::{Conflict, Section, SettingMap};
pub use writable::{NOT_BARE, NULL_INSIDE, unwritable};
