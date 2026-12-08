use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct GithubTokenRecognizer {
	recognizer: PatternRecognizer,
}

impl GithubTokenRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("GITHUB_TOKEN", Vec::new());
		recognizer.add_pattern("GITHUB_TOKEN", r"\bgh[pour]_[A-Za-z0-9]{36,}", 0.9);
		// stateless tokens embed a JWT; the last character excludes a sentence-ending period
		recognizer.add_pattern(
			"GITHUB_INSTALLATION_TOKEN",
			r"\bghs_[A-Za-z0-9._-]{35,}[A-Za-z0-9_-]",
			0.9,
		);
		recognizer.add_pattern(
			"GITHUB_FINE_GRAINED_PAT",
			r"\bgithub_pat_[A-Za-z0-9_]{60,}",
			0.9,
		);

		Self { recognizer }
	}
}

impl Recognizer for GithubTokenRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
