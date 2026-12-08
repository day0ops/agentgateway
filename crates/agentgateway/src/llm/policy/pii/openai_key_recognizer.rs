use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct OpenAIKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl OpenAIKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("OPENAI_KEY", Vec::new());
		// without the T3BlbkFJ marker only a full-length scoped key matches, placeholders are shorter
		recognizer.add_pattern(
			"OPENAI_KEY",
			r"\bsk-(?:(?:proj|svcacct|admin|None)-[A-Za-z0-9_-]{100,}|[A-Za-z0-9_-]{20,}T3BlbkFJ[A-Za-z0-9_-]{20,})",
			0.9,
		);

		Self { recognizer }
	}
}

impl Recognizer for OpenAIKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
