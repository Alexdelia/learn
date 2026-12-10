mod check_command;
#[cfg(test)]
mod check_command_test;
mod command;
#[cfg(test)]
mod command_test;
mod entry;
#[cfg(test)]
mod entry_test;
mod error;
#[cfg(test)]
mod error_test;
mod import_command;
#[cfg(test)]
mod import_command_test;
mod optimize_help;
mod rank_command;
#[cfg(test)]
mod rank_command_test;
mod review_command;
#[cfg(test)]
mod review_command_test;
mod source_command;
#[cfg(test)]
mod source_command_test;
mod sync_help;
#[cfg(test)]
mod test_support;
mod world;

use entry::main;
