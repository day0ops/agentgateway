use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct GitlabTokenRecognizer {
	recognizer: PatternRecognizer,
}

impl GitlabTokenRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("GITLAB_TOKEN", Vec::new());
		// the tail starts with the numeric payload length, so `.directory` is not taken for one
		let routable_tail = r"(?:(?:\.[0-9a-z]{2})?\.[0-9][0-9a-z]{8}\b)?";
		recognizer.add_pattern(
			"GITLAB_TOKEN",
			&format!(
				r"\bgl(?:pat|dt|rtr?|cbt|ptt|ft|imt|oas|soat|ffct|wt)-[A-Za-z0-9_-]{{20,}}{routable_tail}"
			),
			0.9,
		);
		// agent tokens are 50 characters, anything shorter is a kebab-case name
		recognizer.add_pattern(
			"GITLAB_AGENT_TOKEN",
			&format!(r"\bglagent-[A-Za-z0-9_-]{{50,}}{routable_tail}"),
			0.9,
		);
		recognizer.add_pattern(
			"GITLAB_JOB_RUNNER_TOKEN",
			r"\bgljsrt-[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}",
			0.9,
		);

		Self { recognizer }
	}
}

impl Recognizer for GitlabTokenRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
