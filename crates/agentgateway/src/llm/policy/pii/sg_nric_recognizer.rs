use crate::llm::policy::pii::checksum;
use crate::llm::policy::pii::pattern_recognizer::{PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct SgNricRecognizer {
	recognizer: PatternRecognizer,
}

impl SgNricRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("SG_NRIC", Vec::new());
		recognizer.add_pattern_with(
			"SG_NRIC",
			r"\b[STFGMstfgm][0-9]{7}[A-Za-z]\b",
			0.5,
			PatternOptions {
				validator: Some(is_valid_nric),
				..Default::default()
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for SgNricRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

fn is_valid_nric(value: &str) -> bool {
	let value = value.to_ascii_uppercase();
	let (Some(prefix), Some(check)) = (value.bytes().next(), value.bytes().last()) else {
		return false;
	};
	let (offset, letters) = match prefix {
		b'S' => (0, b"JZIHGFEDCBA"),
		b'T' => (4, b"JZIHGFEDCBA"),
		b'F' => (0, b"XWUTRQPNMLK"),
		b'G' => (4, b"XWUTRQPNMLK"),
		// the M table has J where F/G has M
		b'M' => (3, b"XWUTRQPNJLK"),
		_ => return false,
	};
	let sum = checksum::weighted_sum(&checksum::digits(&value), &[2, 7, 6, 5, 4, 3, 2]);
	letters[((sum + offset) % 11) as usize] == check
}
