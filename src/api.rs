use crate::{config::Config, tone::Tone};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone)]
pub struct ApiClient {
    client: reqwest::Client,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("API key is not configured in GNOME Keyring")]
    MissingApiKey,
    #[error("API endpoint must be a valid HTTP or HTTPS URL")]
    InvalidEndpoint,
    #[error("API request failed")]
    Request(#[source] reqwest::Error),
    #[error("The API returned an unsuccessful status: {0}")]
    HttpStatus(reqwest::StatusCode),
    #[error("The API response did not contain corrected text")]
    InvalidResponse,
    #[error("The API response did not contain a model list")]
    InvalidModelsResponse,
}

#[derive(Deserialize)]
struct ModelsResponse {
    data: Vec<ModelInfo>,
}

#[derive(Deserialize)]
struct ModelInfo {
    id: String,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: [Message<'a>; 2],
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: Option<String>,
}

impl ApiClient {
    pub fn new() -> Result<Self, ApiError> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(90))
            .build()
            .map_err(ApiError::Request)?;
        Ok(Self { client })
    }

    pub async fn correct(
        &self,
        config: &Config,
        api_key: &str,
        text: &str,
    ) -> Result<String, ApiError> {
        let tone = config
            .selected_tone()
            .map_err(|_| ApiError::InvalidResponse)?;
        self.correct_with_tone(&config.endpoint, &config.model, api_key, text, tone)
            .await
    }

    pub async fn list_models(
        &self,
        completion_endpoint: &str,
        api_key: Option<&str>,
    ) -> Result<Vec<String>, ApiError> {
        let endpoint = models_endpoint(completion_endpoint)?;
        let mut request = self.client.get(endpoint);
        if let Some(api_key) = api_key.filter(|key| !key.trim().is_empty()) {
            request = request.bearer_auth(api_key);
        }

        let response = request.send().await.map_err(ApiError::Request)?;
        if !response.status().is_success() {
            return Err(ApiError::HttpStatus(response.status()));
        }

        let body: ModelsResponse = response
            .json()
            .await
            .map_err(|_| ApiError::InvalidModelsResponse)?;
        let mut models = body
            .data
            .into_iter()
            .map(|model| model.id.trim().to_owned())
            .filter(|id| !id.is_empty())
            .collect::<Vec<_>>();
        models.sort_unstable();
        models.dedup();
        Ok(models)
    }

    async fn correct_with_tone(
        &self,
        endpoint: &str,
        model: &str,
        api_key: &str,
        text: &str,
        tone: Tone,
    ) -> Result<String, ApiError> {
        if api_key.trim().is_empty() {
            return Err(ApiError::MissingApiKey);
        }
        let prompt = tone.system_prompt();
        let request = ChatRequest {
            model,
            messages: [
                Message {
                    role: "system",
                    content: &prompt,
                },
                Message {
                    role: "user",
                    content: text,
                },
            ],
        };
        let response = self
            .client
            .post(endpoint)
            .bearer_auth(api_key)
            .json(&request)
            .send()
            .await
            .map_err(ApiError::Request)?;
        if !response.status().is_success() {
            return Err(ApiError::HttpStatus(response.status()));
        }
        let body: ChatResponse = response.json().await.map_err(ApiError::Request)?;
        let content = body
            .choices
            .into_iter()
            .next()
            .and_then(|choice| choice.message.content)
            .filter(|content| !content.trim().is_empty())
            .ok_or(ApiError::InvalidResponse)?;
        Ok(content)
    }
}

#[path = "api/endpoint.rs"]
mod endpoint;
pub use endpoint::models_endpoint;

#[cfg(test)]
#[path = "api/tests.rs"]
mod tests;
