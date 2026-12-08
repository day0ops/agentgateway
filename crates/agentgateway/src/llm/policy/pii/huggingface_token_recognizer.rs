use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct HuggingFaceTokenRecognizer {
	recognizer: PatternRecognizer,
}

impl HuggingFaceTokenRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("HUGGINGFACE_TOKEN", Vec::new());
		recognizer.add_pattern(
			"HUGGINGFACE_TOKEN",
			r"\b(?:hf|api_org)_[A-Za-z0-9]{34,}",
			0.9,
		);

		Self { recognizer }
	}
}

impl Recognizer for HuggingFaceTokenRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
