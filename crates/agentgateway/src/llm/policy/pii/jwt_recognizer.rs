use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;

use crate::llm::policy::pii::pattern_recognizer::{PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct JwtRecognizer {
	recognizer: PatternRecognizer,
}

impl JwtRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("JWT", Vec::new());
		// three segments for JWS, five for JWE; payload and signature may be empty
		recognizer.add_pattern_with(
			"JWT",
			r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]*\.[A-Za-z0-9_-]*(?:\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+)?",
			0.9,
			PatternOptions {
				validator: Some(has_jose_header),
				..Default::default()
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for JwtRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

/// The first segment must decode to a JSON object with a string `alg`.
fn has_jose_header(token: &str) -> bool {
	let header = token.split('.').next().unwrap_or_default();
	BASE64_URL_SAFE_NO_PAD
		.decode(header)
		.ok()
		.and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
		.is_some_and(|header| header.get("alg").is_some_and(|alg| alg.is_string()))
}
