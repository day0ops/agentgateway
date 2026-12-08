/// ASCII digits of `value`, skipping everything else.
pub fn digits(value: &str) -> Vec<u32> {
	value.chars().filter_map(|c| c.to_digit(10)).collect()
}

/// Luhn check ignoring spaces and hyphens. All zeros pass.
pub fn luhn(value: &str) -> bool {
	let mut checksum = 0;
	let mut double = false;
	let mut digits = 0;

	for byte in value.bytes().rev() {
		let mut digit = match byte {
			b'0'..=b'9' => u32::from(byte - b'0'),
			b'-' | b' ' => continue,
			_ => return false,
		};
		digits += 1;

		if double {
			digit *= 2;
			if digit > 9 {
				digit -= 9;
			}
		}

		checksum += digit;
		double = !double;
	}

	digits > 0 && checksum % 10 == 0
}

/// Sum of each digit times the weight at the same position.
pub fn weighted_sum(digits: &[u32], weights: &[u32]) -> u32 {
	digits.iter().zip(weights).map(|(d, w)| d * w).sum()
}

const VERHOEFF_D: [[usize; 10]; 10] = [
	[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
	[1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
	[2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
	[3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
	[4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
	[5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
	[6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
	[7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
	[8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
	[9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];

const VERHOEFF_P: [[usize; 10]; 8] = [
	[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
	[1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
	[5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
	[8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
	[9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
	[4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
	[2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
	[7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];

/// Verhoeff check over the ASCII digits of `value`, check digit last.
pub fn verhoeff(value: &str) -> bool {
	let digits = digits(value);
	let check = digits
		.iter()
		.rev()
		.enumerate()
		.fold(0, |c, (i, &d)| VERHOEFF_D[c][VERHOEFF_P[i % 8][d as usize]]);
	!digits.is_empty() && check == 0
}

/// ISO 7064 mod 97-10 check of an IBAN, ignoring spaces.
pub fn iban_mod97(value: &str) -> bool {
	let compact: Vec<u8> = value.bytes().filter(|&b| b != b' ').collect();
	let Some((head, tail)) = compact.split_at_checked(4) else {
		return false;
	};
	let mut remainder = 0;
	for &byte in tail.iter().chain(head) {
		remainder = match byte {
			b'0'..=b'9' => remainder * 10 + u32::from(byte - b'0'),
			b'A'..=b'Z' | b'a'..=b'z' => {
				remainder * 100 + u32::from(byte.to_ascii_uppercase() - b'A') + 10
			},
			_ => return false,
		} % 97;
	}
	remainder == 1
}
