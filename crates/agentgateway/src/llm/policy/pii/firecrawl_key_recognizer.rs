use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct FirecrawlKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl FirecrawlKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("FIRECRAWL_KEY", Vec::new());
		// the key is a UUIDv4 without dashes, so the version and variant nibbles are fixed
		recognizer.add_pattern(
			"FIRECRAWL_KEY",
			r"\bfc-[0-9a-f]{12}4[0-9a-f]{3}[89ab][0-9a-f]{15}\b",
			0.9,
		);

		Self { recognizer }
	}
}

impl Recognizer for FirecrawlKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
