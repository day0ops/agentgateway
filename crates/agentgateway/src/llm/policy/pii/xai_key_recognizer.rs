use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct XaiKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl XaiKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("XAI_KEY", Vec::new());
		recognizer.add_pattern("XAI_KEY", r"\bxai-[A-Za-z0-9_-]{70,}", 0.9);

		Self { recognizer }
	}
}

impl Recognizer for XaiKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
