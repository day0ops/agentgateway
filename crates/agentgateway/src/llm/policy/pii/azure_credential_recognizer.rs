use crate::llm::policy::pii::pattern_recognizer::PatternRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

pub struct AzureCredentialRecognizer {
	recognizer: PatternRecognizer,
}

impl AzureCredentialRecognizer {
	pub fn new() -> Self {
		let mut recognizer = PatternRecognizer::new("AZURE_CREDENTIAL", Vec::new());
		recognizer.add_pattern(
			"AZURE_ENTRA_CLIENT_SECRET",
			r"[A-Za-z0-9_~.-]{3}[0-9]Q~[A-Za-z0-9_~.-]{31,34}",
			0.9,
		);
		// newer keys carry a fixed service signature ahead of the checksum
		recognizer.add_pattern(
			"AZURE_64_BYTE_KEY",
			r"[A-Za-z0-9+/]{76}(?:\+ASt|\+ABa|\+AMC|ACDb|APIM)[A-Za-z0-9+/]{5}[AQgw]==",
			0.9,
		);
		recognizer.add_pattern(
			"AZURE_32_BYTE_KEY",
			r"[A-Za-z0-9+/]{33}(?:\+ASb|\+AEh|\+ARm|AIoT)[A-P][A-Za-z0-9+/]{5}=",
			0.9,
		);
		recognizer.add_pattern("AZURE_AI_KEY", r"\b[A-Za-z0-9]{52}JQQJ9[9DH][A-Za-z0-9][A-L][A-Za-z0-9]{16}[A-Za-z][A-Za-z0-9]{7}(?:[A-Za-z0-9]{2}==)?", 0.9);
		// older keys have no signature, so they are matched by their assignment
		recognizer.add_pattern(
			"AZURE_CONNECTION_STRING_KEY",
			r"\b(?i:AccountKey|SharedAccessKey)=[A-Za-z0-9+/]{40,}={0,2}",
			0.9,
		);
		recognizer.add_pattern(
			"AZURE_SAS_SIGNATURE",
			r"\bsig=(?:[A-Za-z0-9+/]|%[0-9A-Fa-f]{2}){40,}=*",
			0.9,
		);

		Self { recognizer }
	}
}

impl Recognizer for AzureCredentialRecognizer {
	fn recognize(&self, text: &str) -> Vec<super::recognizer_result::RecognizerResult> {
		self.recognizer.recognize(text)
	}
	fn name(&self) -> &str {
		self.recognizer.name()
	}
}
