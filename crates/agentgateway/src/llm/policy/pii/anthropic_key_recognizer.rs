use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct AnthropicKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl AnthropicKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("ANTHROPIC_KEY", Vec::new());
		recognizer.add_pattern(
			"ANTHROPIC_KEY",
			r"\bsk-ant-[a-z]+[0-9]{2}-[A-Za-z0-9_-]{80,}",
			0.9,
		);

		Self { recognizer }
	}
}

impl Recognizer for AnthropicKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
