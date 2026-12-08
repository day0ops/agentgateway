#![allow(dead_code)]

use once_cell::sync::Lazy;

use crate::llm::policy::pii::email_recognizer::EmailRecognizer;
use crate::llm::policy::pii::phone_recognizer::PhoneRecognizer;
use crate::llm::policy::pii::recognizer::Recognizer;

mod anthropic_key_recognizer;
mod aws_access_key_recognizer;
mod azure_credential_recognizer;
mod ca_sin_recognizer;
mod checksum;
mod credit_card_recognizer;
mod email_recognizer;
mod firecrawl_key_recognizer;
mod github_token_recognizer;
mod gitlab_token_recognizer;
mod google_api_key_recognizer;
mod huggingface_token_recognizer;
mod jwt_recognizer;
mod numeric;
mod openai_key_recognizer;
mod openrouter_key_recognizer;
mod pattern_recognizer;
mod perplexity_key_recognizer;
mod phone_recognizer;
mod private_key_recognizer;
mod recognizer;
mod recognizer_result;
mod slack_token_recognizer;
mod stripe_key_recognizer;
mod url_recognizer;
mod us_ssn_recognizer;
mod xai_key_recognizer;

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

pub static OPENAI_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(openai_key_recognizer::OpenAIKeyRecognizer::new()));

pub static ANTHROPIC_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(anthropic_key_recognizer::AnthropicKeyRecognizer::new()));

pub static STRIPE_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(stripe_key_recognizer::StripeKeyRecognizer::new()));

pub static AWS_ACCESS_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(aws_access_key_recognizer::AwsAccessKeyRecognizer::new()));

pub static GOOGLE_API_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(google_api_key_recognizer::GoogleApiKeyRecognizer::new()));

pub static GITHUB_TOKEN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(github_token_recognizer::GithubTokenRecognizer::new()));

pub static GITLAB_TOKEN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(gitlab_token_recognizer::GitlabTokenRecognizer::new()));

pub static HUGGINGFACE_TOKEN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(huggingface_token_recognizer::HuggingFaceTokenRecognizer::new()));

pub static SLACK_TOKEN: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(slack_token_recognizer::SlackTokenRecognizer::new()));

pub static JWT: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(jwt_recognizer::JwtRecognizer::new()));

pub static PRIVATE_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(private_key_recognizer::PrivateKeyRecognizer::new()));

pub static OPENROUTER_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(openrouter_key_recognizer::OpenRouterKeyRecognizer::new()));

pub static PERPLEXITY_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(perplexity_key_recognizer::PerplexityKeyRecognizer::new()));

pub static XAI_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(xai_key_recognizer::XaiKeyRecognizer::new()));

pub static FIRECRAWL_KEY: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(firecrawl_key_recognizer::FirecrawlKeyRecognizer::new()));

pub static AZURE_CREDENTIAL: Lazy<Box<dyn Recognizer + Sync + Send + 'static>> =
	Lazy::new(|| Box::new(azure_credential_recognizer::AzureCredentialRecognizer::new()));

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
