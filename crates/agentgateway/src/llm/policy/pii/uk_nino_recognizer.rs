use crate::llm::policy::pii::pattern_recognizer::{PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct UkNinoRecognizer {
	recognizer: PatternRecognizer,
}

impl UkNinoRecognizer {
	pub fn new() -> Self {
		let context = [
			"national insurance",
			"nino",
			"ni number",
			"ni no",
			"insurance number",
		];
		let mut recognizer = PatternRecognizer::new(
			"UK_NINO",
			context.iter().map(|term| term.to_string()).collect(),
		);
		let options = PatternOptions {
			validator: Some(is_valid_nino),
			..Default::default()
		};
		// mixed spacing would take a following word: `AB123456 A new order`
		recognizer.add_pattern_with(
			"UK_NINO",
			r"\b[A-Z]{2}(?:[0-9]{6}| [0-9]{2} [0-9]{2} [0-9]{2} )[A-D]\b",
			0.5,
			options,
		);
		// lowercase tokens of this shape are usually hex-like identifiers
		recognizer.add_pattern_with(
			"UK_NINO_LOWER",
			r"\b[a-z]{2}(?:[0-9]{6}| [0-9]{2} [0-9]{2} [0-9]{2} )[a-d]\b",
			0.3,
			PatternOptions {
				requires_context: true,
				..options
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for UkNinoRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

/// Prefix rules from HMRC manual NIM39110.
fn is_valid_nino(value: &str) -> bool {
	let mut letters = value.chars().map(|c| c.to_ascii_uppercase());
	let (Some(first), Some(second)) = (letters.next(), letters.next()) else {
		return false;
	};
	let unused = |c| "DFIQUV".contains(c);
	!unused(first)
		&& !unused(second)
		&& second != 'O'
		&& !matches!(
			(first, second),
			('B', 'G') | ('G', 'B') | ('K', 'N') | ('N', 'K') | ('N', 'T') | ('T', 'N') | ('Z', 'Z')
		)
}
