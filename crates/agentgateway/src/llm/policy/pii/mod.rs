#![allow(dead_code)]

use once_cell::sync::Lazy;

use crate::llm::policy::pii::email_recognizer::EmailRecognizer;
use crate::llm::policy::pii::phone_recognizer::PhoneRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

mod au_abn_recognizer;
mod au_medicare_recognizer;
mod au_tfn_recognizer;
mod ca_sin_recognizer;
mod checksum;
mod context;
mod credit_card_recognizer;
mod email_recognizer;
mod iban_recognizer;
mod in_aadhaar_recognizer;
mod in_pan_recognizer;
mod kr_rrn_recognizer;
mod numeric;
mod pattern_recognizer;
mod phone_recognizer;
mod recognizer;
mod recognizer_result;
mod sg_nric_recognizer;
mod uk_nhs_recognizer;
mod uk_nino_recognizer;
mod url_recognizer;
mod us_ssn_recognizer;

pub static EMAIL: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(EmailRecognizer::new()));

pub static PHONE: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(PhoneRecognizer::new()));

pub static CC: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(credit_card_recognizer::CreditCardRecognizer::new()));

pub static SSN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(us_ssn_recognizer::UsSsnRecognizer::new()));

pub static CA_SIN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(ca_sin_recognizer::CaSinRecognizer::new()));

pub static URL: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(url_recognizer::UrlRecognizer::new()));

pub static SG_NRIC: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(sg_nric_recognizer::SgNricRecognizer::new()));

pub static IN_AADHAAR: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(in_aadhaar_recognizer::InAadhaarRecognizer::new()));

pub static IN_PAN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(in_pan_recognizer::InPanRecognizer::new()));

pub static AU_TFN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(au_tfn_recognizer::AuTfnRecognizer::new()));

pub static AU_ABN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(au_abn_recognizer::AuAbnRecognizer::new()));

pub static AU_MEDICARE: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(au_medicare_recognizer::AuMedicareRecognizer::new()));

pub static UK_NINO: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(uk_nino_recognizer::UkNinoRecognizer::new()));

pub static UK_NHS: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(uk_nhs_recognizer::UkNhsRecognizer::new()));

pub static KR_RRN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(kr_rrn_recognizer::KrRrnRecognizer::new()));

pub static IBAN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(iban_recognizer::IbanRecognizer::new()));

#[allow(clippy::borrowed_box)]
pub fn recognizer(
	r: &Box<dyn Recognizer + Sync + Send + 'static>,
	text: &str,
) -> Vec<recognizer_result::RecognizerResult> {
	r.recognize(text)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
