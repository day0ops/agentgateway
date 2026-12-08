use crate::llm::policy::pii::checksum;
use crate::llm::policy::pii::pattern_recognizer::{Boundary, PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct UkNhsRecognizer {
	recognizer: PatternRecognizer,
}

impl UkNhsRecognizer {
	pub fn new() -> Self {
		let context = [
			"nhs",
			"national health service",
			"chi number",
			"health and care number",
		];
		let mut recognizer = PatternRecognizer::new(
			"UK_NHS",
			context.iter().map(|term| term.to_string()).collect(),
		);
		// 3-3-4 is also the US phone shape and 1 in 11 numbers pass the checksum
		recognizer.add_pattern_with(
			"UK_NHS",
			r"\b[0-9]{3} ?[0-9]{3} ?[0-9]{4}\b",
			0.4,
			PatternOptions {
				validator: Some(is_valid_nhs),
				boundary: Boundary::NumberGroup,
				requires_context: true,
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for UkNhsRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

fn is_valid_nhs(value: &str) -> bool {
	let digits = checksum::digits(value);
	let Some((&check, body)) = digits.split_last() else {
		return false;
	};
	// a result of 10 matches no digit, so those numbers are never issued
	let expected = (11 - checksum::weighted_sum(body, &[10, 9, 8, 7, 6, 5, 4, 3, 2]) % 11) % 11;
	// repdigits pass the checksum
	expected == check && body.iter().any(|&d| d != check)
}
