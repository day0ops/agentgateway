use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct OpenRouterKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl OpenRouterKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("OPENROUTER_KEY", Vec::new());
		recognizer.add_pattern("OPENROUTER_KEY", r"\bsk-or-v1-[0-9a-f]{64,}", 0.9);

		Self { recognizer }
	}
}

impl Recognizer for OpenRouterKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
