use crate::llm::policy::pii::email_recognizer::EmailRecognizer;
use crate::llm::policy::pii::pattern_recognizer::{Boundary, PatternOptions, PatternRecognizer};
use crate::llm::policy::pii::phone_recognizer::{PhoneRecognizer, contains_date};
use crate::llm::policy::pii::recognizer::Recognizer;
use crate::llm::policy::pii::url_recognizer::UrlRecognizer;
use crate::llm::policy::pii::{recognizer_result, *};

#[test]
fn test_recognize() {
	let text = "Contact us at support@example.com, call (123) 456-7890, or visit https://example.com for more info. Or try info@domain.org, +1-800-555-1234, and http://another-site.org.";

	// Create recognizers
	let url_recognizer = UrlRecognizer::new();
	let email_recognizer = EmailRecognizer::new();
	let phone_recognizer = PhoneRecognizer::new();

	// Use trait objects for polymorphism
	let recognizers: Vec<&dyn Recognizer> =
		vec![&url_recognizer, &email_recognizer, &phone_recognizer];

	for recognizer in recognizers {
		let results = recognizer.recognize(text);
		println!("Results for {}:", recognizer.name());
		for result in results {
			println!(
				"  [{}-{}] {} (score: {})",
				result.start, result.end, result.matched, result.score
			);
		}
	}
}

#[test]
fn test_email_recognizer() {
	let recognizer = EmailRecognizer::new();

	// Test valid email addresses
	let text = "Contact us at test@example.com or support@mail.domain.org.";
	let results = recognizer.recognize(text);

	assert_eq!(results.len(), 2);
	assert_eq!(results[0].matched, "test@example.com");
	assert_eq!(results[1].matched, "support@mail.domain.org");
	assert!(results[0].score > 0.0);
	assert!(results[1].score > 0.0);
}

#[test]
fn test_phone_recognizer() {
	let recognizer = PhoneRecognizer::new();

	// Test various phone number formats
	let text = "Call us at (123) 456-7890 or +1-800-555-1234 or 555.123.4567 end.";
	let results = recognizer.recognize(text);

	let matched: Vec<(&str, &str)> = results
		.iter()
		.map(|r| (r.matched.as_str(), &text[r.start..r.end]))
		.collect();
	assert_eq!(
		matched,
		vec![
			("(123) 456-7890", "(123) 456-7890"),
			("+1-800-555-1234", "+1-800-555-1234"),
			("555.123.4567", "555.123.4567"),
		]
	);
}

#[test]
fn test_phone_recognizer_does_not_cross_line_breaks() {
	let recognizer = PhoneRecognizer::new();
	let text = "Call (212) 555-0100\n123 in the next line";

	let results = recognizer.recognize(text);

	assert!(
		results
			.iter()
			.any(|result| result.matched == "(212) 555-0100"),
		"expected the phone number before the line break to be recognized, got {results:?}"
	);
}

#[test]
fn test_phone_recognizer_adjacent_numbers() {
	let recognizer = PhoneRecognizer::new();
	let cases: &[(&str, &[&str])] = &[
		(
			"numbers: 212-555-0100 1-800-555-1234 done",
			&["212-555-0100", "1-800-555-1234"],
		),
		(
			"numbers: 212-555-0100 +1-800-555-1234 done",
			&["212-555-0100", "+1-800-555-1234"],
		),
		(
			"+1 212 555 0100 +44 20 7946 0958",
			&["+1 212 555 0100", "+44 20 7946 0958"],
		),
		(
			"212-555-0100,646-555-0199",
			&["212-555-0100", "646-555-0199"],
		),
		(
			"212-555-0100, +1-646-555-0199",
			&["212-555-0100", "+1-646-555-0199"],
		),
		(
			"212-555-0100;646-555-0199",
			&["212-555-0100", "646-555-0199"],
		),
		(
			"212-555-0100; +1 646 555 0199",
			&["212-555-0100", "+1 646 555 0199"],
		),
		(
			"212-555-0100\t646-555-0199",
			&["212-555-0100", "646-555-0199"],
		),
		(
			"212-555-0100\t+1-646-555-0199",
			&["212-555-0100", "+1-646-555-0199"],
		),
		(
			"(212) 555-0100 (646) 555-0199",
			&["(212) 555-0100", "(646) 555-0199"],
		),
		(
			"(212) 555-0100, (646) 555-0199",
			&["(212) 555-0100", "(646) 555-0199"],
		),
		(
			"+1 (212) 555-0100 +1 (646) 555-0199",
			&["+1 (212) 555-0100", "+1 (646) 555-0199"],
		),
		(
			"212.555.0100 646.555.0199",
			&["212.555.0100", "646.555.0199"],
		),
		(
			"212-555-0100 / 646-555-0199",
			&["212-555-0100", "646-555-0199"],
		),
		(
			"call 212-555-0100 or +1-646-555-0199 or (718) 555-0142.",
			&["212-555-0100", "+1-646-555-0199", "(718) 555-0142"],
		),
		(
			"212-555-0100 646-555-0199 718-555-0142",
			&["212-555-0100", "646-555-0199", "718-555-0142"],
		),
	];
	let failures: Vec<_> = cases
		.iter()
		.filter_map(|(text, want)| {
			let spans: Vec<&str> = recognizer
				.recognize(text)
				.iter()
				.map(|r| &text[r.start..r.end])
				.collect();
			(spans != *want).then(|| format!("{text:?}: got {spans:?}, want {want:?}"))
		})
		.collect();
	assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn test_credit_card_recognizer() {
	let recognizer = credit_card_recognizer::CreditCardRecognizer::new();

	let text =
		"Valid cards: 4111-1111-1111-1111 and 5555-5555-5555-4444. Invalid card: 4111-1111-1111-1112";
	let results = recognizer.recognize(text);

	let matches: Vec<&str> = results
		.iter()
		.map(|result| result.matched.as_str())
		.collect();
	assert_eq!(matches, vec!["4111-1111-1111-1111", "5555-5555-5555-4444"]);
}

#[test]
fn test_ssn_recognizer() {
	let recognizer = us_ssn_recognizer::UsSsnRecognizer::new();

	// Test SSN patterns (using test numbers)
	let text = "SSN: 123-45-6789 or 536-90-4413";
	let results = recognizer.recognize(text);

	// Should find SSN patterns
	assert!(!results.is_empty());
	for result in results {
		assert!(result.score > 0.0);
		assert!(result.matched.contains("-"));
	}
}

#[test]
fn test_ca_sin_recognizer() {
	let recognizer = ca_sin_recognizer::CaSinRecognizer::new();

	// Test formatted SINs with hyphens (using test numbers)
	let text = "SIN: 046-454-286 or 130-692-544";
	let results = recognizer.recognize(text);

	// Should find formatted SIN patterns
	assert!(!results.is_empty());
	for result in results {
		assert!(result.score > 0.0);
		assert!(result.matched.contains("-"));
		// Verify it's 9 digits with hyphens
		let digits_only: String = result
			.matched
			.chars()
			.filter(|c| c.is_ascii_digit())
			.collect();
		assert_eq!(digits_only.len(), 9);
	}
}

#[test]
fn test_ca_sin_recognizer_formatted_with_spaces() {
	let recognizer = ca_sin_recognizer::CaSinRecognizer::new();

	// Test formatted SINs with spaces
	let text = "SIN: 046 454 286 or 987 654 324";
	let results = recognizer.recognize(text);

	// Should find formatted SIN patterns
	assert!(!results.is_empty());
	for result in results {
		assert!(result.score > 0.0);
		// Verify it's 9 digits
		let digits_only: String = result
			.matched
			.chars()
			.filter(|c| c.is_ascii_digit())
			.collect();
		assert_eq!(digits_only.len(), 9);
	}
}

#[test]
fn test_ca_sin_recognizer_unformatted() {
	let recognizer = ca_sin_recognizer::CaSinRecognizer::new();

	// Test unformatted SINs (using test numbers)
	let text = "SIN: 046454286 or 456789015";
	let results = recognizer.recognize(text);

	// Should find unformatted SIN patterns (lower confidence)
	assert!(!results.is_empty());
	for result in results {
		assert!(result.score > 0.0);
		// Verify it's exactly 9 digits
		assert_eq!(result.matched.len(), 9);
		assert!(result.matched.chars().all(|c| c.is_ascii_digit()));
	}
}

#[test]
fn test_ca_sin_recognizer_mixed_formats() {
	let recognizer = ca_sin_recognizer::CaSinRecognizer::new();

	// Test mixed formats
	let text = "SINs: 046-454-286, 987 654 324, and 456789015";
	let results = recognizer.recognize(text);

	// Should find all three formats
	assert!(results.len() >= 3);

	let matched_texts: Vec<&str> = results.iter().map(|r| r.matched.as_str()).collect();

	// Check for formatted with hyphens
	assert!(matched_texts.contains(&"046-454-286"));
	// Check for formatted with spaces
	assert!(matched_texts.contains(&"987 654 324"));
	// Check for unformatted
	assert!(matched_texts.contains(&"456789015"));

	// Verify scores: formatted should have higher confidence
	for result in results {
		if result.matched.contains("-") || result.matched.contains(" ") {
			assert!(
				result.score >= 0.7,
				"Formatted SIN should have score >= 0.7, got {}",
				result.score
			);
		} else {
			assert!(
				result.score >= 0.3,
				"Unformatted SIN should have score >= 0.3, got {}",
				result.score
			);
		}
	}
}

#[test]
fn test_pattern_recognizer() {
	let mut recognizer = PatternRecognizer::new("TEST", vec!["test".to_string()]);
	recognizer.add_pattern("test", r"\btest\b", 1.0);
	let results = recognizer.recognize("this is a test string");
	assert_eq!(
		results,
		vec![recognizer_result::RecognizerResult {
			entity_type: "TEST".to_string(),
			matched: "test".to_string(),
			start: 10,
			end: 14,
			score: 1.0,
		}]
	);
}

#[test]
fn test_multiple_recognizers() {
	let text = "User: john.doe@example.com, Phone: (555) 123-4567, Website: https://example.com, Card: 4111-1111-1111-1111, SSN: 123-45-6789";

	let email_recognizer = EmailRecognizer::new();
	let phone_recognizer = PhoneRecognizer::new();
	let url_recognizer = UrlRecognizer::new();
	let cc_recognizer = credit_card_recognizer::CreditCardRecognizer::new();
	let ssn_recognizer = us_ssn_recognizer::UsSsnRecognizer::new();

	let recognizers: Vec<&dyn Recognizer> = vec![
		&email_recognizer,
		&phone_recognizer,
		&url_recognizer,
		&cc_recognizer,
		&ssn_recognizer,
	];

	let mut total_results = 0;
	for recognizer in recognizers {
		let results = recognizer.recognize(text);
		total_results += results.len();

		// Each recognizer should find at least one match
		assert!(
			!results.is_empty(),
			"{} found no matches",
			recognizer.name()
		);

		for result in results {
			assert!(
				result.score > 0.0,
				"Score should be positive for {}",
				recognizer.name()
			);
			assert!(
				!result.matched.is_empty(),
				"Match should not be empty for {}",
				recognizer.name()
			);
		}
	}

	// Should find multiple types of PII
	assert!(
		total_results >= 5,
		"Expected at least 5 total matches, got {total_results}"
	);
}

#[test]
fn test_luhn() {
	assert!(checksum::luhn("4111 1111 1111 1111"));
	assert!(checksum::luhn("046-454-286"));
	assert!(!checksum::luhn("4111111111111112"));
	assert!(!checksum::luhn(""));
	assert!(!checksum::luhn("12a4"));
	assert!(!checksum::luhn("4111.1111"));
	assert!(checksum::luhn("000000000"));
}

#[test]
fn test_digits() {
	assert_eq!(checksum::digits("12-3 4"), vec![1, 2, 3, 4]);
}

const GROUP: &str = r"\b\d{3}\b";
const GROUP_PAIR: &str = r"\b\d{3} \d{3}\b";

fn pattern_matches(regex: &str, options: PatternOptions, text: &str) -> Vec<String> {
	let mut recognizer = PatternRecognizer::new("TEST", vec![]);
	recognizer.add_pattern_with("test", regex, 1.0, options);
	let results = recognizer.recognize(text);
	for result in &results {
		assert_eq!(result.matched, &text[result.start..result.end]);
	}
	results.into_iter().map(|r| r.matched).collect()
}

fn with_validator(validator: fn(&str) -> bool) -> PatternOptions {
	PatternOptions {
		validator: Some(validator),
		..Default::default()
	}
}

fn with_boundary(boundary: Boundary) -> PatternOptions {
	PatternOptions {
		boundary,
		..Default::default()
	}
}

#[test]
fn test_pattern_options() {
	let cases: &[(&str, PatternOptions, &str, &[&str])] = &[
		(
			GROUP,
			PatternOptions::default(),
			"111 1.222",
			&["111", "222"],
		),
		(
			GROUP,
			with_validator(|m| m != "000"),
			"111 000 1.222",
			&["111", "222"],
		),
		(
			GROUP,
			with_boundary(Boundary::Number),
			"111 000 1.222 333. 444.5 5,666",
			&["111", "000", "333", "666"],
		),
		(
			GROUP_PAIR,
			with_boundary(Boundary::Number),
			"9 111 222 9",
			&["111 222"],
		),
		(
			GROUP_PAIR,
			with_boundary(Boundary::NumberGroup),
			"9 111 222",
			&[],
		),
		(
			GROUP_PAIR,
			with_boundary(Boundary::NumberGroup),
			"111 222 9",
			&[],
		),
		(
			GROUP_PAIR,
			with_boundary(Boundary::NumberGroup),
			"a 111 222, 9",
			&["111 222"],
		),
		(
			GROUP,
			with_boundary(Boundary::NumberGroup),
			"9 111 9",
			&["111"],
		),
		(
			GROUP_PAIR,
			PatternOptions::default(),
			"111 222 333 444",
			&["111 222", "333 444"],
		),
	];
	for (regex, options, text, want) in cases {
		assert_eq!(
			pattern_matches(regex, *options, text),
			*want,
			"{regex} {options:?} on {text:?}"
		);
	}
}

#[test]
fn test_pattern_retries_after_rejected_match() {
	assert_eq!(
		pattern_matches(
			GROUP_PAIR,
			with_validator(|m| m == "222 333"),
			"111 222 333"
		),
		vec!["222 333"]
	);
	assert_eq!(
		pattern_matches(
			GROUP_PAIR,
			with_validator(|m| m.ends_with('3')),
			"111 222 333 444 555"
		),
		vec!["222 333"]
	);
}

#[test]
fn test_pattern_skips_long_rejected_match() {
	let text = "1".repeat(2_000_000);
	assert!(pattern_matches(r"\d+", with_validator(|_| false), &text).is_empty());
}

#[test]
fn test_pattern_drops_empty_matches() {
	assert_eq!(
		pattern_matches(r"\d*", PatternOptions::default(), "aé12b"),
		vec!["12"]
	);
}

#[test]
fn test_continues_number() {
	let continues = |text: &str, matched: &str| {
		let start = text.find(matched).unwrap();
		numeric::continues_number(text, start, start + matched.len())
	};
	assert!(continues("x -0.000088782 y", "000088782"));
	assert!(numeric::continues_number("12345", 1, 5));
	assert!(numeric::continues_number("12345", 0, 4));
	assert!(numeric::continues_number("123.4", 0, 3));
	assert!(!continues("SIN 046454286.", "046454286"));
	assert!(!continues("a 1,234", "234"));
	assert!(!numeric::continues_number("123,456", 0, 3));
	assert!(!continues("é123 x", "123"));
	assert!(!numeric::continues_number("123", 0, 3));
	assert!(!continues("x 1.", "1"));
}

#[test]
fn test_credit_card_recognizer_retries_overlapping_candidate() {
	let recognizer = credit_card_recognizer::CreditCardRecognizer::new();
	let matched = |text: &str| -> Vec<String> {
		recognizer
			.recognize(text)
			.into_iter()
			.map(|r| r.matched)
			.collect()
	};
	assert_eq!(
		matched("x 4000 4111 1111 1111 1111"),
		vec!["4111 1111 1111 1111"]
	);
	assert_eq!(matched("378282246310005"), vec!["378282246310005"]);
	assert_eq!(matched("4111 1111 1111 1111."), vec!["4111 1111 1111 1111"]);
}

#[test]
fn test_credit_card_recognizer_skips_decimals() {
	let recognizer = credit_card_recognizer::CreditCardRecognizer::new();
	for text in ["0.4111111111111111", "4111111111111111.5"] {
		let results = recognizer.recognize(text);
		assert!(results.is_empty(), "{text:?}: got {results:?}");
	}
}

fn assert_spans(recognizer: &dyn Recognizer, cases: &[(&str, &[&str])]) {
	let failures: Vec<_> = cases
		.iter()
		.filter_map(|(text, want)| {
			let mut results = recognizer.recognize(text);
			results.sort_by_key(|r| r.start);
			let spans: Vec<&str> = results.iter().map(|r| &text[r.start..r.end]).collect();
			let matched: Vec<&str> = results.iter().map(|r| r.matched.as_str()).collect();
			(spans != *want || matched != *want)
				.then(|| format!("{text:?}: got {spans:?} (matched {matched:?}), want {want:?}"))
		})
		.collect();
	assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn test_ca_sin_recognizer_validates() {
	let recognizer = ca_sin_recognizer::CaSinRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("046 454 286", &["046 454 286"]),
			("046-454-286", &["046-454-286"]),
			("046454286", &["046454286"]),
			(
				"SIN: 046-454-286 or 130-692-544",
				&["046-454-286", "130-692-544"],
			),
			("987 654 324", &["987 654 324"]),
			("456789015", &["456789015"]),
			("900 000 001", &["900 000 001"]),
			("My SIN is 046 454 286.", &["046 454 286"]),
			("046-454-286,130-692-544", &["046-454-286", "130-692-544"]),
			("ref 123 046 454 286", &["046 454 286"]),
			("000000000", &[]),
			("000 000 000", &[]),
			("000-000-000", &[]),
			("046-454 286", &[]),
			("046 454-286", &[]),
			// 8 series
			("846454288", &[]),
			("846 454 288", &[]),
			("123 456 789", &[]),
			("123456789", &[]),
			("046 454 287", &[]),
			("-0.000088782", &[]),
			("The coefficient is -0.000088782.", &[]),
			("1.046454286", &[]),
			("046454286.5", &[]),
			("046 454 286.5", &[]),
			("1046454286", &[]),
		],
	);
}

#[test]
fn test_ssn_recognizer_validates() {
	let recognizer = us_ssn_recognizer::UsSsnRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("536-90-4413", &["536-90-4413"]),
			("536 90 4413", &["536 90 4413"]),
			("536.90.4413", &["536.90.4413"]),
			("536904413", &["536904413"]),
			("899-12-3456", &["899-12-3456"]),
			("001-01-0001", &["001-01-0001"]),
			("My SSN is 536-90-4413.", &["536-90-4413"]),
			(
				"SSN: 123-45-6789 or 536-90-4413",
				&["123-45-6789", "536-90-4413"],
			),
			("123-45-6789,536-90-4413", &["123-45-6789", "536-90-4413"]),
			("1001,536904413", &["536904413"]),
			("000-12-3456 536-90-4413", &["536-90-4413"]),
			("Bond 101.25 2028", &[]),
			("101-25 2028", &[]),
			("101 25-2028", &[]),
			("536-90.4413", &[]),
			("000-12-3456", &[]),
			("666-12-3456", &[]),
			("900-12-3456", &[]),
			("912-34-5678", &[]),
			("999-99-9999", &[]),
			("123-00-4567", &[]),
			("123-45-0000", &[]),
			("12345-6789", &[]),
			("123-456789", &[]),
			("-0.000088782", &[]),
			("1.536904413", &[]),
			("536904413.5", &[]),
			("1.536-90-4413", &[]),
			("536-90-4413.5", &[]),
			("5369044130", &[]),
			("x536904413", &[]),
		],
	);
}

#[test]
fn test_phone_recognizer_skips_dates() {
	let recognizer = PhoneRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("2028-05-05", &[]),
			("Report due on 2028-05-05.", &[]),
			("Maturity 2028-11-15", &[]),
			("1999-12-31", &[]),
			("due (2028-05-05)", &[]),
			("due (2028-05-05", &[]),
			("2028.05.05", &[]),
			("05.11.2028", &[]),
			("15-11-2028", &[]),
			("11-15-2028", &[]),
			("2028-5-5", &[]),
			("backup-2028-05-05-full.tar", &[]),
			("2028-05-05(UTC)", &[]),
			("app-2028-05-05-12.log", &[]),
			("id 2028-05-05-1234567", &[]),
			("2028-05-05T10:30:00Z", &[]),
			("2028-05-05 10:30:00", &[]),
			// Dusseldorf numbers, the year is not 19xx or 20xx
			("0211-12-12", &["0211-12-12"]),
			("0211-12-1234", &["0211-12-1234"]),
			("2028-05-05 415 555 2671", &["415 555 2671"]),
			("415 555 2671 2028-05-05", &["415 555 2671"]),
		],
	);
}

#[test]
fn test_phone_recognizer_skips_decimals() {
	let recognizer = PhoneRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("40.7128 -74.0060", &[]),
			("-33.8688 151.2093", &[]),
			("37.774929 -122.419416", &[]),
			("(40.7128, -74.0060)", &[]),
			("3.4155552671", &[]),
			("0.4155552671", &[]),
			("1.5 2.5 3.5 4.5 5.5", &[]),
			("089.1234567", &["089.1234567"]),
			("030.12345678", &["030.12345678"]),
			("020.79460958", &["020.79460958"]),
			(".4155552671", &["4155552671"]),
			("4155552671.", &["4155552671"]),
			("212.555.0100", &["212.555.0100"]),
			("+1.4155552671", &["+1.4155552671"]),
			("(415) 555.1234", &["(415) 555.1234"]),
			("415 555.1234", &["415 555.1234"]),
		],
	);
}

#[test]
fn test_contains_date() {
	for word in [
		"2028-05-05",
		"2028.05.05",
		"05.11.2028",
		"15-11-2028",
		"11-15-2028",
		"(2028-05-05)",
		"2028-05-05.",
		"2028-05-05-",
		"2028-05-05(",
		"2028-05-05-12.",
		"12-2028-05-05",
		"1999-1-1",
	] {
		assert!(contains_date(word), "{word:?} should be a date");
	}
	for word in [
		"2028-13-05",
		"2028-05-32",
		"31-31-2028",
		"415-555-2671",
		"0211-12-12",
		"2128-05-05",
		"2028-05.05",
		"12028-05-05",
		"2028-05-051",
		"20280505",
		// Arabic-Indic digits
		"٢٠٢٨-٠٥-٠٥",
	] {
		assert!(!contains_date(word), "{word:?} should not be a date");
	}
}

#[test]
fn test_phone_recognizer_skips_card_shaped_runs() {
	let recognizer = PhoneRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("4111 1111 1111 1112", &[]),
			("4111-1111-1111-1112", &[]),
			("Card 4111-1111-1111-1112.", &[]),
			("3782 822463 10005", &[]),
			("3782-822463-10005", &[]),
			("4111 1111 1111 1111 123", &[]),
			("(4111 1111 1111 1111)", &[]),
			("4111 1111 1111 1112 415 555 2671", &["415 555 2671"]),
			("415 555 2671 4111 1111 1111 1111", &["415 555 2671"]),
			("020 7946 0958 4111 1111 1111 1111", &["020 7946 0958"]),
			("415 555 2671 5555 5555 5555 4440", &["415 555 2671"]),
			("4111 1111 1111 1111 0207 946 0958", &["0207 946 0958"]),
			("5555 5555 5555 4440 3782 822463 10005", &[]),
			("1111 1111 1111 3782 822463 10005", &[]),
			("0301 2345 6789", &["0301 2345 6789"]),
		],
	);
}

#[test]
fn test_phone_recognizer_trims_span_edges() {
	let recognizer = PhoneRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("Call (415-555-2671)", &["415-555-2671"]),
			("(415) 555-2671", &["(415) 555-2671"]),
			("x 12 -415 555 2671", &["415 555 2671"]),
		],
	);
}

#[test]
fn test_url_recognizer() {
	let recognizer = UrlRecognizer::new();
	let whole = [
		"https://example.com?token=abc",
		"https://example.com#frag",
		"https://example.com:8443/secret/path",
		"http://localhost:8080/admin",
		"http://10.0.0.1/admin",
		"http://[::1]:8080/a",
		"http://example.com:99999999/a",
		"www.example.com:8080/a?b=c",
		"HTTPS://EXAMPLE.COM/A",
		"https://www.test.com/a",
		"https://user:pass@example.com/x",
		"postgres://admin:hunter2@db.internal:5432/app",
		"https://example.community/secret",
		"http://my-svc.default.svc.cluster.local:8080/admin",
		"https://münchen.de/a",
		"https://example.com/a?q[]=1",
		"https://example.com/a*b",
	];
	let cases: Vec<(&str, &[&str])> = whole
		.iter()
		.map(|url| (*url, std::slice::from_ref(url)))
		.collect();
	assert_spans(&recognizer, &cases);

	assert_spans(
		&recognizer,
		&[
			(
				"See https://example.com/docs.",
				&["https://example.com/docs"],
			),
			("Is it https://example.com/a?!", &["https://example.com/a"]),
			("(see https://example.com/a)", &["https://example.com/a"]),
			(
				"https://en.wikipedia.org/wiki/Rust_(language), ok",
				&["https://en.wikipedia.org/wiki/Rust_(language)"],
			),
			(
				"see [docs](https://example.com/a_(b)) now",
				&["https://example.com/a_(b)"],
			),
			("see `https://example.com/a` ok", &["https://example.com/a"]),
			("**https://example.com/a**", &["https://example.com/a"]),
			("[https://example.com/a]", &["https://example.com/a"]),
			("<https://example.com/a>", &["https://example.com/a"]),
			(
				r#"{"url": "https://example.com/a"}"#,
				&["https://example.com/a"],
			),
			(
				"['https://a.com','https://b.com']",
				&["https://a.com", "https://b.com"],
			),
			(
				"Visit https://example.com or http://another-site.org or www.test.com",
				&[
					"https://example.com",
					"http://another-site.org",
					"www.test.com",
				],
			),
			(
				"see www.example.com, www2.example.org; ok",
				&["www.example.com", "www2.example.org"],
			),
			(
				"详见https://example.com/a。然后",
				&["https://example.com/a"],
			),
			(
				"https://example.com/users/{id}",
				&["https://example.com/users/"],
			),
		],
	);
}

#[test]
fn test_url_recognizer_negatives() {
	let recognizer = UrlRecognizer::new();
	for text in [
		"main.py",
		"lib.rs",
		"script.sh",
		"README.md",
		"e.g.in",
		"example.com",
		"localhost:8080/admin",
		"10.0.0.1/admin",
		"std::vector",
		"http://",
		"https://.",
		"C://Users/x",
		"ratio 3://4",
		"mailto:a@b.com",
		"awww.cute.com",
		"www. test",
	] {
		let results = recognizer.recognize(text);
		assert!(results.is_empty(), "{text:?}: got {results:?}");
	}
}

#[test]
fn test_url_recognizer_trims_long_tail() {
	let recognizer = UrlRecognizer::new();
	let text = format!("https://example.com/{}", ")".repeat(200_000));
	assert_spans(&recognizer, &[(&text, &["https://example.com/"])]);
}

#[test]
fn test_has_context() {
	let has = |text: &str, matched: &str, term: &str| {
		let start = text.find(matched).unwrap();
		context::has_context(
			text,
			start,
			start + matched.len(),
			&[context::normalize(term)],
		)
	};
	let long_url = format!("https://example.com/{}?aadhaar=123", "a".repeat(300));
	let glued_before = format!("{}aadhaar 123", "x".repeat(300));
	let glued_after = format!("123 aadhaar{}", "x".repeat(300));
	let far_before = format!("tfn {}123", "x ".repeat(100_000));
	let near_before = format!("{}tfn 123", "x ".repeat(100_000));
	let cases: &[(&str, &str, bool)] = &[
		("my tfn is 123", "tfn", true),
		("my TFN is 123", "tfn", true),
		("123 is my tfn", "tfn", true),
		("tfn:123", "tfn", true),
		("123(tfn)", "tfn", true),
		("tfn a b c d 123", "tfn", true),
		("123 a b c d tfn", "tfn", true),
		("tfn a b c d e 123", "tfn", false),
		("123 a b c d e tfn", "tfn", false),
		("stfn 123", "tfn", false),
		("tfns 123", "tfn", false),
		("123", "tfn", false),
		("my tfn is 123", "abn", false),
		("tfn\n123", "tfn", true),
		("123\ntfn", "tfn", true),
		("tax file number: 123", "tax file number", true),
		("Tax  File\tNumber: 123", "tax file number", true),
		("tax_file_number=123", "tax file number", true),
		(r#"{"taxFileNumber":"123"}"#, "tax file number", true),
		("Tax-File-Number 123", "tax file number", true),
		("tax file numbers 123", "tax file number", false),
		("tax number file 123", "tax file number", false),
		("tax file number a b c 123", "tax file number", false),
		("customerTfn 123", "tfn", true),
		("TFNNumber 123", "tfn", true),
		(r#"{"NHSNumber":"123"}"#, "nhs", true),
		("NINumber: 123", "ni number", true),
		("customerTFN 123", "tfn", true),
		("TFNS 123", "tfn", false),
		("my e-mail is 123", "e-mail", true),
		("my re-mail is 123", "e-mail", false),
		("no. 123", "no.", true),
		(
			"numéro d'assurance sociale 123",
			"numéro d'assurance sociale",
			true,
		),
		("주민등록번호는 123", "주민등록번호", true),
		("आधार संख्या 123", "आधार", true),
		(&long_url, "aadhaar", true),
		(&glued_before, "aadhaar", false),
		(&glued_after, "aadhaar", false),
		(&far_before, "tfn", false),
		(&near_before, "tfn", true),
	];
	for (text, term, want) in cases {
		let shown: String = text.chars().take(60).collect();
		assert_eq!(
			has(text, "123", term),
			*want,
			"{term:?} near 123 in {shown:?}"
		);
	}
	assert!(!has("x tfn123tfn y", "tfn123tfn", "tfn"));
}

#[test]
fn test_normalize_context() {
	for text in [
		"taxFileNumber",
		"tax_file_number",
		"Tax-File  Number",
		"TAXFileNumber",
		" tax\tfile\nnumber ",
	] {
		assert_eq!(context::normalize(text), "tax file number", "{text:?}");
	}
	assert_eq!(context::normalize("my TFN"), "my tfn");
}

#[test]
fn test_pattern_requires_context() {
	let mut recognizer = PatternRecognizer::new("TEST", vec!["Code".to_string()]);
	recognizer.add_pattern_with(
		"test",
		GROUP,
		1.0,
		PatternOptions {
			requires_context: true,
			..Default::default()
		},
	);
	assert_spans(
		&recognizer,
		&[
			("my code is 111", &["111"]),
			("my number is 111", &[]),
			("codes 111", &[]),
			("encode 111", &[]),
			("code 111\nand 222", &["111", "222"]),
			(&"123 ".repeat(50_000), &[]),
			(&"123,".repeat(50_000), &[]),
		],
	);

	let results = recognizer.recognize(&format!("code,{}", "123,".repeat(50_000)));
	assert!(!results.is_empty());
	assert!(results.iter().all(|r| r.end <= 300), "{:?}", results.last());
}

#[test]
fn test_weighted_sum() {
	assert_eq!(checksum::weighted_sum(&[1, 2, 3], &[4, 5, 6]), 32);
	assert_eq!(checksum::weighted_sum(&[], &[1]), 0);
}

#[test]
fn test_sg_nric_recognizer() {
	let recognizer = sg_nric_recognizer::SgNricRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("T9912345H", &["T9912345H"]),
			("T9900001A", &["T9900001A"]),
			("S1234567D", &["S1234567D"]),
			("F1234567N", &["F1234567N"]),
			("G1234567X", &["G1234567X"]),
			("M1234567K", &["M1234567K"]),
			("M3960741N", &["M3960741N"]),
			("my id is t9912345h.", &["t9912345h"]),
			("(T9912345H) and S1234567D", &["T9912345H", "S1234567D"]),
			("S1234567A", &[]),
			("T1234567D", &[]),
			("F1234567J", &[]),
			("G1234567N", &[]),
			("M1234567X", &[]),
			("M1234567B", &[]),
			("A1234567D", &[]),
			("S123456D", &[]),
			("S12345678D", &[]),
			("XS1234567D", &[]),
			("S1234567DX", &[]),
			("\u{17F}1234567D", &[]),
			("S1234567\u{212A}", &[]),
			("S\u{661}\u{662}34567D", &[]),
		],
	);
}

#[test]
fn test_verhoeff() {
	assert!(checksum::verhoeff("2363"));
	assert!(checksum::verhoeff("2345 6789 0124"));
	assert!(!checksum::verhoeff("2364"));
	assert!(!checksum::verhoeff(""));
}

#[test]
fn test_in_aadhaar_recognizer() {
	let recognizer = in_aadhaar_recognizer::InAadhaarRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("2345 6789 0124", &["2345 6789 0124"]),
			("5123 4567 8903", &["5123 4567 8903"]),
			("2777 7777 7774", &["2777 7777 7774"]),
			("3987 6543 2178", &["3987 6543 2178"]),
			("id 4912 3456 7893.", &["4912 3456 7893"]),
			("my aadhaar is 512345678903", &["512345678903"]),
			("Aadhar: 234567890124", &["234567890124"]),
			("aadhaar:234567890124", &["234567890124"]),
			("234567890124(aadhaar)", &["234567890124"]),
			("aadhaar\n234567890124", &["234567890124"]),
			("मेरा आधार 512345678903 है", &["512345678903"]),
			("2777 7777 7772", &[]),
			("aadhaar 512345678904", &[]),
			("2345 6789 0125", &[]),
			("1234 5678 9012", &[]),
			("0345 6789 0124", &[]),
			("order 234567890124 shipped", &[]),
			("uid 234567890124", &[]),
			("card 2345 6789 0124 5678", &[]),
			("card 1111 2345 6789 0124", &[]),
			("aadhaar 2345678901240", &[]),
			("aadhaar 1.234567890124", &[]),
			("aadhaar 234567890124.5", &[]),
			("\u{662}\u{663}\u{664}\u{665} 6789 0124", &[]),
			("aadhaar \u{662}34567890124", &[]),
		],
	);
}

#[test]
fn test_in_pan_recognizer() {
	let recognizer = in_pan_recognizer::InPanRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("PAN ABCPD1234E", &["ABCPD1234E"]),
			("pan: AAACB1234Z", &["AAACB1234Z"]),
			("ABCPD1234E is my permanent account number", &["ABCPD1234E"]),
			(
				"PAN ABCPD1234E, also AAAHA0001A.",
				&["ABCPD1234E", "AAAHA0001A"],
			),
			("ABCPD1234E", &[]),
			("sku ABCPD1234E shipped", &[]),
			("company ABCPD1234E", &[]),
			("PAN ABCXD1234E", &[]),
			("PAN ABCKD1234E", &[]),
			("PAN ABCPD0000E", &[]),
			("PAN abcpd1234e", &[]),
			("PAN ABCPD123E", &[]),
			("PAN ABCPD12345E", &[]),
			("PAN XABCPD1234E", &[]),
			("PAN ABCPD\u{661}\u{662}\u{663}\u{664}E", &[]),
		],
	);
}

#[test]
fn test_au_tfn_recognizer() {
	let recognizer = au_tfn_recognizer::AuTfnRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("my TFN is 123 456 782", &["123 456 782"]),
			("Tax file number: 123456782", &["123456782"]),
			("tax file no. 123 456 782", &["123 456 782"]),
			("TFN 876 543 210.", &["876 543 210"]),
			("tfn 876543210", &["876543210"]),
			("TFNNumber 123456782", &["123456782"]),
			("ref 123 456 782 shipped", &[]),
			("123456782", &[]),
			("tfn 123 456 783", &[]),
			("TFN 000 000 000", &[]),
			("TFN 111 111 111", &[]),
			("TFN 333 333 333", &[]),
			("TFN 444 444 444", &[]),
			("TFN 987 654 321", &[]),
			("tfn 12345677", &[]),
			("tfn 123 456 782 123", &[]),
			("tfn 12 123 456 782", &[]),
			("tfn 1234567820", &[]),
			("tfn 123456782.5", &[]),
			("tfn \u{661}23 456 782", &[]),
		],
	);
}

#[test]
fn test_au_abn_recognizer() {
	let recognizer = au_abn_recognizer::AuAbnRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("ABN 51 824 753 556.", &["51 824 753 556"]),
			("51 824 753 556", &["51 824 753 556"]),
			("abn: 51824753556", &["51824753556"]),
			("ABN 89 000 000 019", &["89 000 000 019"]),
			("order 51824753556 shipped", &[]),
			("51 824 753 557", &[]),
			("abn 51824753557", &[]),
			("abn 01824753556", &[]),
			("abn 518247535560", &[]),
			("abn 51824753556.5", &[]),
			("card 51 824 753 556 12", &[]),
			("12 51 824 753 556", &[]),
			("budget 10 000 000 000 EUR", &[]),
			("abn 10000000000", &[]),
			("call +61 400 000 250 now", &[]),
			("abn +61400000250", &[]),
			("\u{665}1 824 753 556", &[]),
			("abn \u{665}1824753556", &[]),
		],
	);
}

#[test]
fn test_au_medicare_recognizer() {
	let recognizer = au_medicare_recognizer::AuMedicareRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("card 2123 45670 1.", &["2123 45670 1"]),
			("card 2123 45670 1 2", &["2123 45670 1 2"]),
			("Medicare 2123456701", &["2123456701"]),
			("medicare 21234567012", &["21234567012"]),
			("2987 65434 1", &["2987 65434 1"]),
			("order 2123456701 shipped", &[]),
			("2123 45671 1", &[]),
			("2123 45670 0", &[]),
			("medicare 2123456700", &[]),
			("1123 45670 1", &[]),
			("7123 45670 1", &[]),
			("card 2123 45670 1 23", &[]),
			("12 2123 45670 1", &[]),
			("medicare 212345670123", &[]),
			("medicare 2123456701.5", &[]),
			("\u{662}123 45670 1", &[]),
			("medicare 2\u{661}23456701", &[]),
		],
	);
}

#[test]
fn test_uk_nino_recognizer() {
	let recognizer = uk_nino_recognizer::UkNinoRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("NINO AB123456C.", &["AB123456C"]),
			("NINO AB 12 34 56 C", &["AB 12 34 56 C"]),
			("CE 12 34 56 A", &["CE 12 34 56 A"]),
			("my ni number is ab123456c", &["ab123456c"]),
			("nino: ce 12 34 56 a", &["ce 12 34 56 a"]),
			("NINumber: ab123456c", &["ab123456c"]),
			("ref AB123456 A new order", &[]),
			("nino ab123456 a new order", &[]),
			("AB 123456 C", &[]),
			("AB 12 34 56C", &[]),
			("commit ce123456a", &[]),
			("ab123456c", &[]),
			("NINO Ab123456c", &[]),
			("QQ123456C", &[]),
			("nino qq123456c", &[]),
			("AB123456E", &[]),
			("AB123456", &[]),
			("AB1234567C", &[]),
			("XAB123456C", &[]),
			("AB123456CX", &[]),
			("\u{212A}A123456A", &[]),
			("A\u{17F}123456A", &[]),
			("AB \u{661}\u{662} 34 56 C", &[]),
		],
	);

	let unused = [
		"BG", "GB", "NK", "KN", "TN", "NT", "ZZ", "DA", "FA", "IA", "QA", "UA", "VA", "AD", "AF", "AI",
		"AO", "AQ", "AU", "AV",
	];
	for prefix in unused {
		let text = format!("{prefix}123456A");
		assert!(recognizer.recognize(&text).is_empty(), "{text}");
	}
}

#[test]
fn test_uk_nhs_recognizer() {
	let recognizer = uk_nhs_recognizer::UkNhsRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("NHS number 999 000 0018.", &["999 000 0018"]),
			("NHS number: 9990000026", &["9990000026"]),
			("9995550008 is my nhs number", &["9995550008"]),
			("NHS 999 000 0050", &["999 000 0050"]),
			("CHI number 999 000 0018", &["999 000 0018"]),
			(r#"{"NHSNumber":"9990000018"}"#, &["9990000018"]),
			("NHSNumber: 999 000 0018", &["999 000 0018"]),
			("999 000 0018", &[]),
			("Call 999 000 0018 today", &[]),
			("ref 9990000018 shipped", &[]),
			("NHS 999 000 0019", &[]),
			("NHS 9990000017", &[]),
			("NHS 999 000 0000", &[]),
			("NHS 999 123 4560", &[]),
			("NHS 000 000 0000", &[]),
			("NHS 111 111 1111", &[]),
			("NHS 99900000180", &[]),
			("NHS 999 000 0018 123", &[]),
			("NHS 12 999 000 0018", &[]),
			("NHS 9990000018.5", &[]),
			("NHS \u{669}99 000 0018", &[]),
		],
	);
}

#[test]
fn test_kr_rrn_recognizer() {
	let recognizer = kr_rrn_recognizer::KrRrnRecognizer::new();
	assert_spans(
		&recognizer,
		&[
			("RRN 990101-3234567.", &["990101-3234567"]),
			("991231-4000000", &["991231-4000000"]),
			("000229-3123456", &["000229-3123456"]),
			("040229-3123456", &["040229-3123456"]),
			("000229-7123456", &["000229-7123456"]),
			("960229-1234567", &["960229-1234567"]),
			("주민등록번호는 9901013234567", &["9901013234567"]),
			("rrn: 9901013234567", &["9901013234567"]),
			("9901013234567 is my 주민번호", &["9901013234567"]),
			("외국인등록번호 9901017234567", &["9901017234567"]),
			("9901013234567", &[]),
			("order 9901013234567 shipped", &[]),
			("RRN 901301-1234567", &[]),
			("RRN 900001-1234567", &[]),
			("RRN 900132-1234567", &[]),
			("RRN 900431-1234567", &[]),
			("RRN 900230-1234567", &[]),
			("RRN 000229-1123456", &[]),
			("RRN 000229-5123456", &[]),
			("RRN 010229-3123456", &[]),
			("RRN 900101-9234567", &[]),
			("RRN 900101-0234567", &[]),
			("RRN 900101-12345678", &[]),
			("RRN 1900101-1234568", &[]),
			("RRN 900101-123456", &[]),
			("RRN 1.900101-1234567", &[]),
			("RRN 99010132345678", &[]),
			("RRN \u{669}90101-3234567", &[]),
			("RRN 990101-\u{663}234567", &[]),
		],
	);
}

#[test]
fn test_iban_mod97() {
	assert!(checksum::iban_mod97("GB82 WEST 1234 5698 7654 32"));
	assert!(checksum::iban_mod97("gb82west12345698765432"));
	assert!(!checksum::iban_mod97("GB82 WEST 1234 5698 7654 33"));
	assert!(!checksum::iban_mod97("GB82-WEST-1234-5698-7654-32"));
	assert!(!checksum::iban_mod97("GB8"));
	assert!(!checksum::iban_mod97(""));
}

#[test]
fn test_iban_recognizer() {
	let recognizer = iban_recognizer::IbanRecognizer::new();
	let specimens = [
		"GB82 WEST 1234 5698 7654 32",
		"GB82WEST12345698765432",
		"DE89 3704 0044 0532 0130 00",
		"DE89370400440532013000",
		"NL91 ABNA 0417 1643 00",
		"FR14 2004 1010 0505 0001 3M02 606",
		"NO93 8601 1117 947",
		"RU02 0445 2560 0407 0281 0412 3456 7890 1",
		"MT84 MALT 0110 0001 2345 MTLC AST0 01S",
		"BE68 5390 0754 7034",
		"CH93 0076 2011 6238 5295 7",
		"gb82 west 1234 5698 7654 32",
		"GB98WEST12345698000008",
	];
	for iban in specimens {
		assert_spans(&recognizer, &[(iban, &[iban])]);
	}
	assert_spans(
		&recognizer,
		&[
			(
				"GB82 WEST 1234 5698 7654 32 TEST",
				&["GB82 WEST 1234 5698 7654 32"],
			),
			(
				"GB82 WEST 1234 5698 7654 32 1234",
				&["GB82 WEST 1234 5698 7654 32"],
			),
			(
				"(DE89 3704 0044 0532 0130 00), thanks",
				&["DE89 3704 0044 0532 0130 00"],
			),
			(
				"from DE89370400440532013000 to GB82 WEST 1234 5698 7654 32",
				&["DE89370400440532013000", "GB82 WEST 1234 5698 7654 32"],
			),
			("GB82 WEST 1234 5698 7654 33", &[]),
			("GB00WEST12345698000026", &[]),
			("GB01WEST12345698000008", &[]),
			("GB99WEST12345698000087", &[]),
			("GB82WEST123456987654", &[]),
			("GB82 WEST 1234 5698 7654", &[]),
			("XX82WEST12345698765432", &[]),
			("DE89370400440532013000ABC", &[]),
			("DE893704004405320130001", &[]),
			("GB82 WEST 1234 5698 7654 3212", &[]),
			("XDE89370400440532013000", &[]),
			("DE89370400440532013000_x", &[]),
			("GB82  WEST 1234 5698 7654 32", &[]),
			("GB 82WEST12345698765432", &[]),
			("GB82 WE ST 1234 5698 7654 32", &[]),
			("GB82-WEST-1234-5698-7654-32", &[]),
			("GB82 \u{212A}EST 1234 5698 7654 32", &[]),
			("DE\u{668}\u{669}370400440532013000", &[]),
			("DE89370400440532013000\u{663}", &[]),
		],
	);
}
