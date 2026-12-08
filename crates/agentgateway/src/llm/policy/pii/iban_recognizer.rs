use regex::Regex;

use super::checksum;
use super::recognizer::Recognizer;
use super::recognizer_result::RecognizerResult;

/// Takes exactly the country's length: a greedy regex would swallow the next word and fail mod 97.
pub struct IbanRecognizer {
	prefix: Regex,
}

impl IbanRecognizer {
	pub fn new() -> Self {
		Self {
			prefix: Regex::new(r"\b[A-Za-z]{2}[0-9]{2}").unwrap(),
		}
	}
}

/// IBAN length per country code, from the SWIFT IBAN Registry.
fn iban_length(country: &str) -> Option<usize> {
	Some(match country {
		"NO" => 15,
		"BE" => 16,
		"DK" | "FI" | "FK" | "FO" | "GL" | "NL" | "SD" => 18,
		"MK" | "SI" => 19,
		"AT" | "BA" | "EE" | "KZ" | "LT" | "LU" | "MN" | "XK" => 20,
		"CH" | "HR" | "LI" | "LV" => 21,
		"BG" | "BH" | "CR" | "DE" | "GB" | "GE" | "IE" | "ME" | "RS" | "VA" => 22,
		"AE" | "GI" | "IL" | "IQ" | "OM" | "SO" | "TL" => 23,
		"AD" | "CZ" | "ES" | "MD" | "PK" | "RO" | "SA" | "SE" | "SK" | "TN" | "VG" => 24,
		"LY" | "PT" | "ST" => 25,
		"IS" | "TR" => 26,
		"BI" | "DJ" | "FR" | "GR" | "IT" | "MC" | "MR" | "SM" => 27,
		"AL" | "AZ" | "BY" | "CY" | "DO" | "GT" | "HN" | "HU" | "LB" | "NI" | "PL" | "SV" => 28,
		"BR" | "EG" | "PS" | "QA" | "UA" => 29,
		"JO" | "KW" | "MU" | "YE" => 30,
		"MT" | "SC" => 31,
		"LC" => 32,
		"RU" => 33,
		_ => return None,
	})
}

/// End of the `len` IBAN characters from `start`, allowing one space between 4-character groups.
fn scan(text: &str, start: usize, len: usize) -> Option<usize> {
	let bytes = text.as_bytes();
	let mut end = start;
	let mut count = 0;
	while count < len {
		match bytes.get(end) {
			Some(b) if b.is_ascii_alphanumeric() => count += 1,
			Some(b' ')
				if count.is_multiple_of(4) && bytes.get(end + 1).is_some_and(u8::is_ascii_alphanumeric) => {},
			_ => return None,
		}
		end += 1;
	}
	let glued = text[end..]
		.chars()
		.next()
		.is_some_and(|c| c.is_alphanumeric() || c == '_');
	(!glued).then_some(end)
}

fn is_valid_iban(value: &str) -> bool {
	// these pass mod 97 but check digit generation never yields them
	!matches!(&value[2..4], "00" | "01" | "99") && checksum::iban_mod97(value)
}

impl Recognizer for IbanRecognizer {
	fn recognize(&self, text: &str) -> Vec<RecognizerResult> {
		let mut results = Vec::new();
		let mut pos = 0;
		while let Some(prefix) = self.prefix.find_at(text, pos) {
			pos = prefix.end();
			let start = prefix.start();
			let Some(end) = iban_length(&prefix.as_str()[..2].to_ascii_uppercase())
				.and_then(|len| scan(text, start, len))
			else {
				continue;
			};
			let matched = &text[start..end];
			if !is_valid_iban(matched) {
				continue;
			}
			results.push(RecognizerResult {
				entity_type: self.name().to_string(),
				matched: matched.to_string(),
				start,
				end,
				score: 0.6,
			});
			pos = end;
		}
		results
	}
	fn name(&self) -> &str {
		"IBAN"
	}
}
