use crate::bridge_command::BRIDGE_COMMAND;

#[test]
fn bridge_command_runs_anki_bridge_module() {
	assert_eq!(BRIDGE_COMMAND.program, "python");
	assert_eq!(BRIDGE_COMMAND.argument_list, ["-m", "anki_bridge"]);
}

#[test]
fn bridge_command_displays_as_typed_in_a_shell() {
	assert_eq!(BRIDGE_COMMAND.to_string(), "python -m anki_bridge");
}
