use crate::llm::policy::pii::checksum;
use crate::llm::policy::pii::pattern_recognizer::{Boundary, PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct AuAbnRecognizer {
	recognizer: PatternRecognizer,
}

impl AuAbnRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new(
			"AU_ABN",
			vec!["abn".to_string(), "australian business number".to_string()],
		);
		recognizer.add_pattern_with(
			"AU_ABN_SPACED",
			r"\b[0-9]{2} [0-9]{3} [0-9]{3} [0-9]{3}\b",
			0.7,
			PatternOptions {
				validator: Some(is_valid_abn),
				boundary: Boundary::NumberGroup,
				..Default::default()
			},
		);
		// 11-digit runs are common, such as phone numbers with a country code
		recognizer.add_pattern_with(
			"AU_ABN_BARE",
			r"\b[0-9]{11}\b",
			0.4,
			PatternOptions {
				validator: Some(is_valid_abn),
				boundary: Boundary::Number,
				requires_context: true,
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for AuAbnRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		let mut results = self.recognizer.recognize(text);
		// `+61 400 000 250` is a phone number
		results.retain(|r| !text[..r.start].ends_with('+'));
		results
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

fn is_valid_abn(value: &str) -> bool {
	let mut digits = checksum::digits(value);
	match digits.first_mut() {
		// the ABR algorithm subtracts 1 from the first digit
		Some(first) if *first != 0 => *first -= 1,
		_ => return false,
	}
	let sum = checksum::weighted_sum(&digits, &[10, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19]);
	// `10 000 000 000` sums to zero
	sum != 0 && sum.is_multiple_of(89)
}
