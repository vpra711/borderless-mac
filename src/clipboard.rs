// clipboard related functions

#[derive(Debug, Clone, Copy)]
pub enum ClipboardPostAction {
	Other = 0,
	Desktop = 1,
	MsPaint = 2
}

impl TryFrom<u32> for ClipboardPostAction {
	type Error = &'static str;

	fn try_from(value: u32) -> Result<ClipboardPostAction, <ClipboardPostAction as TryFrom<u32>>::Error> {
		match value {
			0 => Ok(ClipboardPostAction::Other),
			1 => Ok(ClipboardPostAction::Desktop),
			2 => Ok(ClipboardPostAction::MsPaint),
			_ => Err("unknown value")
		}
	}
}
