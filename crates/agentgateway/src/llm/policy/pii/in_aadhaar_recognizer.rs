use crate::llm::policy::pii::checksum;
use crate::llm::policy::pii::pattern_recognizer::{Boundary, PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct InAadhaarRecognizer {
	recognizer: PatternRecognizer,
}

impl InAadhaarRecognizer {
	pub fn new() -> Self {
		let context = ["aadhaar", "aadhar", "adhaar", "adhar", "uidai", "आधार"];
		let mut recognizer = PatternRecognizer::new(
			"IN_AADHAAR",
			context.iter().map(|term| term.to_string()).collect(),
		);
		recognizer.add_pattern_with(
			"IN_AADHAAR_SPACED",
			r"\b[2-9][0-9]{3} [0-9]{4} [0-9]{4}\b",
			0.7,
			PatternOptions {
				validator: Some(checksum::verhoeff),
				boundary: Boundary::NumberGroup,
				..Default::default()
			},
		);
		// order numbers and tracking IDs are often 12 digits
		recognizer.add_pattern_with(
			"IN_AADHAAR_BARE",
			r"\b[2-9][0-9]{11}\b",
			0.4,
			PatternOptions {
				validator: Some(checksum::verhoeff),
				boundary: Boundary::Number,
				requires_context: true,
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for InAadhaarRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
