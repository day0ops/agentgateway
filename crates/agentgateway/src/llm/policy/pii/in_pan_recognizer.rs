use crate::llm::policy::pii::pattern_recognizer::{PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct InPanRecognizer {
	recognizer: PatternRecognizer,
}

impl InPanRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new(
			"IN_PAN",
			vec!["pan".to_string(), "permanent account number".to_string()],
		);
		// the fourth letter is the holder type; SKU-like tokens share the shape
		recognizer.add_pattern_with(
			"IN_PAN",
			r"\b[A-Z]{3}[ABCFGHJLPT][A-Z][0-9]{4}[A-Z]\b",
			0.5,
			PatternOptions {
				validator: Some(is_valid_pan),
				requires_context: true,
				..Default::default()
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for InPanRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

/// Serials run from 0001 to 9999.
fn is_valid_pan(value: &str) -> bool {
	!value.contains("0000")
}
