use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct GoogleApiKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl GoogleApiKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("GOOGLE_API_KEY", Vec::new());
		recognizer.add_pattern("GOOGLE_API_KEY", r"\bAIza[0-9A-Za-z_-]{35,}", 0.9);
		recognizer.add_pattern("GOOGLE_AUTH_KEY", r"\bAQ\.[0-9A-Za-z_-]{48,}", 0.9);

		Self { recognizer }
	}
}

impl Recognizer for GoogleApiKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
