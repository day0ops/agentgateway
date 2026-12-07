const WINDOW_TOKENS: usize = 5;
/// Per-side cap so long unbroken runs are not rescanned for every match.
const MAX_WINDOW_CHARS: usize = 256;

/// True when a normalized term is within `WINDOW_TOKENS` tokens before `start` or after `end`.
pub fn has_context(text: &str, start: usize, end: usize, terms: &[String]) -> bool {
	let (head, tail) = (&text[..start], &text[end..]);
	// searched separately so a multi-word term cannot straddle the match
	let before = normalize(&head[head.len() - window_len(head.chars().rev())..]);
	let after = normalize(&tail[..window_len(tail.chars())]);
	terms
		.iter()
		.any(|term| contains_term(&before, term) || contains_term(&after, term))
}

/// Lowercases and splits words: `tax_file_number` and `TAXFileNumber` become `tax file number`.
pub fn normalize(text: &str) -> String {
	let mut normalized = String::with_capacity(text.len());
	let mut after_lowercase = false;
	let mut after_uppercase = false;
	let mut chars = text.chars().peekable();
	while let Some(c) = chars.next() {
		let separator = c.is_whitespace() || matches!(c, '_' | '-');
		let acronym_end = after_uppercase && chars.peek().is_some_and(|next| next.is_lowercase());
		let word_break = separator || (c.is_uppercase() && (after_lowercase || acronym_end));
		if word_break && !normalized.is_empty() && !normalized.ends_with(' ') {
			normalized.push(' ');
		}
		if !separator {
			normalized.extend(c.to_lowercase());
		}
		after_lowercase = c.is_lowercase();
		after_uppercase = c.is_uppercase();
	}
	normalized.truncate(normalized.trim_end().len());
	normalized
}

fn window_len(chars: impl Iterator<Item = char>) -> usize {
	let mut len = 0;
	let mut word_start = 0;
	let mut tokens = 0;
	let mut in_token = false;
	for (n, c) in chars.enumerate() {
		if n == MAX_WINDOW_CHARS {
			// a word cut by the cap must not turn into a whole-word hit
			return if c.is_alphanumeric() { word_start } else { len };
		}
		if !c.is_whitespace() {
			in_token = true;
		} else if in_token {
			in_token = false;
			tokens += 1;
			if tokens == WINDOW_TOKENS {
				return len;
			}
		}
		len += c.len_utf8();
		if !c.is_alphanumeric() {
			word_start = len;
		}
	}
	len
}

fn contains_term(window: &str, term: &str) -> bool {
	if term.is_empty() {
		return false;
	}
	if !is_latin_term(term) {
		return window.contains(term);
	}
	window.match_indices(term).any(|(i, m)| {
		let before = window[..i].chars().next_back();
		let after = window[i + m.len()..].chars().next();
		!before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
	})
}

fn is_latin_term(term: &str) -> bool {
	term
		.chars()
		.all(|c| matches!(c, ' ' | '\'' | '.') || is_latin_letter(c))
}

fn is_latin_letter(c: char) -> bool {
	c.is_alphabetic() && matches!(c as u32, 0..=0x024F | 0x1E00..=0x1EFF)
}
