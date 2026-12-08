use crate::llm::policy::pii::checksum;
use crate::llm::policy::pii::pattern_recognizer::{Boundary, PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct AuMedicareRecognizer {
	recognizer: PatternRecognizer,
}

impl AuMedicareRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("AU_MEDICARE", vec!["medicare".to_string()]);
		// the optional last digit is the individual reference number
		recognizer.add_pattern_with(
			"AU_MEDICARE_SPACED",
			r"\b[2-6][0-9]{3} [0-9]{5} [0-9](?: [0-9])?\b",
			0.7,
			PatternOptions {
				validator: Some(is_valid_medicare),
				boundary: Boundary::NumberGroup,
				..Default::default()
			},
		);
		recognizer.add_pattern_with(
			"AU_MEDICARE_BARE",
			r"\b[2-6][0-9]{9,10}\b",
			0.4,
			PatternOptions {
				validator: Some(is_valid_medicare),
				boundary: Boundary::Number,
				requires_context: true,
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for AuMedicareRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

fn is_valid_medicare(value: &str) -> bool {
	let digits = checksum::digits(value);
	let (Some(&check), Some(&issue)) = (digits.get(8), digits.get(9)) else {
		return false;
	};
	// issue numbers start at 1
	checksum::weighted_sum(&digits[..8], &[1, 3, 7, 9, 1, 3, 7, 9]) % 10 == check && issue != 0
}
