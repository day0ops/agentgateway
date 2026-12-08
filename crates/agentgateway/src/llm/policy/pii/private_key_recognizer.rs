use crate::llm::policy::pii::pattern_recognizer::{PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

const MIN_KEY_MATERIAL_RUN: usize = 40;

pub struct PrivateKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl PrivateKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("PRIVATE_KEY", Vec::new());
		// an unterminated block runs to the end of the text so a truncated key is not leaked
		recognizer.add_pattern_with(
			"PRIVATE_KEY",
			r"(?s)-----BEGIN (?:[A-Z0-9]+ ){0,2}PRIVATE KEY(?: BLOCK)?-----.*?(?:-----END (?:[A-Z0-9]+ ){0,2}PRIVATE KEY(?: BLOCK)?-----|\z)",
			0.95,
			PatternOptions {
				validator: Some(has_key_material),
				..Default::default()
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for PrivateKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

/// A header mention alone must not mask what follows it.
fn has_key_material(block: &str) -> bool {
	let Some((_, body)) = block["-----BEGIN ".len()..].split_once("-----") else {
		return false;
	};
	if is_terminated(body) {
		body
			.as_bytes()
			.split(|b| !is_base64(b))
			.any(|run| run.len() >= MIN_KEY_MATERIAL_RUN)
	} else {
		starts_with_key_material(body)
	}
}

fn is_base64(byte: &u8) -> bool {
	byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=')
}

fn is_terminated(body: &str) -> bool {
	body.rfind("-----END ").is_some_and(|footer| {
		let footer = &body[footer..];
		footer.ends_with("PRIVATE KEY-----") || footer.ends_with("PRIVATE KEY BLOCK-----")
	})
}

/// Without a footer only a key right after the header counts, later base64-like text is unrelated.
fn starts_with_key_material(body: &str) -> bool {
	// JSON-escaped keys carry literal `\n` line breaks
	let body = body.replace("\\r", "\r").replace("\\n", "\n");
	let mut lines = body.lines().map(str::trim);
	let is_key_material =
		|line: &str| line.bytes().take_while(is_base64).count() >= MIN_KEY_MATERIAL_RUN;
	match lines.next() {
		Some("") => lines
			.find(|line| !line.is_empty() && !is_encapsulated_header(line))
			.is_some_and(is_key_material),
		Some(line) => is_key_material(line),
		None => false,
	}
}

/// RFC 1421 `Name: value` lines such as `Proc-Type` and `DEK-Info` precede an encrypted key.
fn is_encapsulated_header(line: &str) -> bool {
	line.split_once(": ").is_some_and(|(name, _)| {
		!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
	})
}
