mod command;
#[cfg(test)]
mod command_test;
mod entry;
#[cfg(test)]
mod entry_test;
mod error;
#[cfg(test)]
mod error_test;
mod optimize_help;
mod sync_help;
mod world;

use entry::main;
