use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct PerplexityKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl PerplexityKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("PERPLEXITY_KEY", Vec::new());
		recognizer.add_pattern("PERPLEXITY_KEY", r"\bpplx-[A-Za-z0-9]{48,}", 0.9);

		Self { recognizer }
	}
}

impl Recognizer for PerplexityKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
