use crate::llm::policy::pii::pattern_recognizer::{PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct AwsAccessKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl AwsAccessKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("AWS_ACCESS_KEY", Vec::new());
		recognizer.add_pattern_with(
			"AWS_ACCESS_KEY",
			r"\b(?:AKIA|ASIA|ABIA|ACCA)[A-Z0-9]{16}\b",
			0.9,
			PatternOptions {
				validator: Some(is_not_docs_sample),
				..Default::default()
			},
		);

		Self { recognizer }
	}
}

impl Recognizer for AwsAccessKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}

/// AWS documentation keys end in EXAMPLE.
fn is_not_docs_sample(value: &str) -> bool {
	!value.ends_with("EXAMPLE")
}
