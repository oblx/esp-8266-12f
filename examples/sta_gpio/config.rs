//! Compile-time config from env (`scripts/flash.sh` sources `.env`).

pub const STA_SSID: &[u8] = match option_env!("ESP12F_STA_SSID") {
	Some(v) => v.as_bytes(),
	None => b"",
};
pub const STA_PASS: &[u8] = match option_env!("ESP12F_STA_PASS") {
	Some(v) => v.as_bytes(),
	None => b"",
};
pub const WEB_PORT: u16 = match option_env!("ESP12F_WEB_PORT") {
	Some(v) => match parse_u16(v) {
		Some(n) => n,
		None => 80,
	},
	None => 80,
};
pub const BAUD: u32 = match option_env!("ESP12F_BAUD") {
	Some(v) => match parse_u32(v) {
		Some(n) => n,
		None => 115_200,
	},
	None => 115_200,
};

const fn parse_u16(s: &str) -> Option<u16> {
	let bytes = s.as_bytes();
	if bytes.is_empty() {
		return None;
	}
	let mut val: u16 = 0;
	let mut i = 0;
	while i < bytes.len() {
		let b = bytes[i];
		if b < b'0' || b > b'9' {
			return None;
		}
		val = match val.checked_mul(10) {
			Some(v) => match v.checked_add((b - b'0') as u16) {
				Some(r) => r,
				None => return None,
			},
			None => return None,
		};
		i += 1;
	}
	Some(val)
}

const fn parse_u32(s: &str) -> Option<u32> {
	let bytes = s.as_bytes();
	if bytes.is_empty() {
		return None;
	}
	let mut val: u32 = 0;
	let mut i = 0;
	while i < bytes.len() {
		let b = bytes[i];
		if b < b'0' || b > b'9' {
			return None;
		}
		val = match val.checked_mul(10) {
			Some(v) => match v.checked_add((b - b'0') as u32) {
				Some(r) => r,
				None => return None,
			},
			None => return None,
		};
		i += 1;
	}
	Some(val)
}
