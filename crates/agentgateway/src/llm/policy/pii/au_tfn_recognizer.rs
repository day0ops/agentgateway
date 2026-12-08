use crate::llm::policy::pii::checksum;
use crate::llm::policy::pii::pattern_recognizer::{Boundary, PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct AuTfnRecognizer {
	recognizer: PatternRecognizer,
}

impl AuTfnRecognizer {
	pub fn new() -> Self {
		let context = ["tfn", "tax file number", "tax file no"];
		let mut recognizer = PatternRecognizer::new(
			"AU_TFN",
			context.iter().map(|term| term.to_string()).collect(),
		);
		// 1 in 11 nine-digit numbers pass the checksum
		recognizer.add_pattern_with(
			"AU_TFN",
			r"\b[0-9]{3} ?[0-9]{3} ?[0-9]{3}\b",
			0.4,
			PatternOptions {
				validator: Some(is_valid_tfn),
				boundary: Boundary::NumberGroup,
				requires_context: true,
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for AuTfnRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

fn is_valid_tfn(value: &str) -> bool {
	let sum = checksum::weighted_sum(&checksum::digits(value), &[1, 4, 3, 7, 5, 8, 6, 9, 10]);
	// all zeros is the ATO "no TFN quoted" code
	sum != 0 && sum.is_multiple_of(11)
}
