use chrono::NaiveDate;

use crate::llm::policy::pii::checksum;
use crate::llm::policy::pii::pattern_recognizer::{Boundary, PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct KrRrnRecognizer {
	recognizer: PatternRecognizer,
}

impl KrRrnRecognizer {
	pub fn new() -> Self {
		let context = [
			"rrn",
			"resident registration",
			"주민등록",
			"주민번호",
			"외국인등록",
			"외국인번호",
		];
		let mut recognizer = PatternRecognizer::new(
			"KR_RRN",
			context.iter().map(|term| term.to_string()).collect(),
		);
		let options = PatternOptions {
			validator: Some(is_valid_rrn),
			boundary: Boundary::Number,
			..Default::default()
		};
		// seventh digit 9 or 0 means born in the 1800s
		recognizer.add_pattern_with("KR_RRN", r"\b[0-9]{6}-[1-8][0-9]{6}\b", 0.6, options);
		recognizer.add_pattern_with(
			"KR_RRN_BARE",
			r"\b[0-9]{6}[1-8][0-9]{6}\b",
			0.3,
			PatternOptions {
				requires_context: true,
				..options
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for KrRrnRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

/// Checks the birth date only. New or changed numbers since October 2020 have no checksum.
fn is_valid_rrn(value: &str) -> bool {
	let digits = checksum::digits(value);
	let &[y1, y2, m1, m2, d1, d2, century, ..] = digits.as_slice() else {
		return false;
	};
	let century = if matches!(century, 3 | 4 | 7 | 8) {
		2000
	} else {
		1900
	};
	let year = century + (y1 * 10 + y2) as i32;
	NaiveDate::from_ymd_opt(year, m1 * 10 + m2, d1 * 10 + d2).is_some()
}
