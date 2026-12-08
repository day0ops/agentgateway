use crate::llm::policy::pii::pattern_recognizer::{PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct SlackTokenRecognizer {
	recognizer: PatternRecognizer,
}

impl SlackTokenRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("SLACK_TOKEN", Vec::new());
		// these token types always lead with a numeric segment
		recognizer.add_pattern(
			"SLACK_TOKEN",
			r"\b(?:xoxe\.)?(?:xox[bceops]|xapp)-[0-9][0-9A-Za-z-]{9,}",
			0.9,
		);
		recognizer.add_pattern_with(
			"SLACK_LEGACY_TOKEN",
			r"\b(?:xoxe\.)?(?:xox[ar]|xwfp)-[0-9A-Za-z-]{10,}",
			0.9,
			PatternOptions {
				validator: Some(has_numeric_id),
				..Default::default()
			},
		);
		recognizer.add_pattern(
			"SLACK_SESSION_COOKIE",
			r"\bxoxd-[A-Za-z0-9%/+_=-]{50,}",
			0.9,
		);
		recognizer.add_pattern(
			"SLACK_WEBHOOK",
			r"https://hooks\.slack\.com/(?:services|workflows|triggers)/T[A-Z0-9]+/[A-Za-z0-9/]{20,}",
			0.9,
		);

		Self { recognizer }
	}
}

impl Recognizer for SlackTokenRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

/// Real tokens carry numeric IDs; placeholders like `xoxa-your-token-here` do not.
fn has_numeric_id(token: &str) -> bool {
	token
		.split_once('-')
		.is_some_and(|(_, body)| body.bytes().any(|b| b.is_ascii_digit()))
}
