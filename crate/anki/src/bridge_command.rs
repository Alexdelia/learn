use core::fmt;

pub const BRIDGE_COMMAND: BridgeCommand = BridgeCommand {
	argument_list: ["-m", "anki_bridge"],
	program: "python",
};

#[derive(Clone, Copy, Debug)]
pub struct BridgeCommand {
	pub argument_list: [&'static str; 2],
	pub program: &'static str,
}

impl fmt::Display for BridgeCommand {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{} {}", self.program, self.argument_list.join(" "))
	}
}
