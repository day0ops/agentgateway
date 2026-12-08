use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct StripeKeyRecognizer {
	recognizer: PatternRecognizer,
}

impl StripeKeyRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("STRIPE_KEY", Vec::new());
		recognizer.add_pattern(
			"STRIPE_KEY",
			r"\b(?:[sr]k_(?:live|test)_[A-Za-z0-9]{16,}|sk_org_[A-Za-z0-9_]{16,})",
			0.9,
		);

		Self { recognizer }
	}
}

impl Recognizer for StripeKeyRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
