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

pub fn models_endpoint(completion_endpoint: &str) -> Result<reqwest::Url, ApiError> {
    let mut url =
        reqwest::Url::parse(completion_endpoint).map_err(|_| ApiError::InvalidEndpoint)?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(ApiError::InvalidEndpoint);
    }

    let segments = url
        .path_segments()
        .ok_or(ApiError::InvalidEndpoint)?
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();
    let base_length = if let Some(version_index) = segments
        .iter()
        .rposition(|segment| is_version_segment(segment))
    {
        version_index + 1
    } else if segments.len() >= 2
        && segments[segments.len() - 2] == "chat"
        && segments[segments.len() - 1] == "completions"
    {
        segments.len() - 2
    } else if segments
        .last()
        .is_some_and(|segment| matches!(*segment, "completions" | "models"))
    {
        segments.len() - 1
    } else {
        segments.len()
    };

    let base = segments[..base_length].join("/");
    let path = if base.is_empty() {
        "/models".to_owned()
    } else {
        format!("/{base}/models")
    };
    url.set_path(&path);
    url.set_fragment(None);
    Ok(url)
}

fn is_version_segment(segment: &str) -> bool {
    segment
        .strip_prefix('v')
        .is_some_and(|version| !version.is_empty() && version.chars().all(|ch| ch.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::{ApiClient, ApiError, models_endpoint};
    use crate::{config::Config, tone::Tone};
    use serde_json::Value;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    async fn server(status: &str, payload: &str) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let status = status.to_owned();
        let payload = payload.to_owned();
        let task = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 4096];
            loop {
                let read = stream.read(&mut buffer).await.unwrap();
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
                let request_text = String::from_utf8_lossy(&request);
                if let Some((headers, body)) = request_text.split_once("\r\n\r\n") {
                    let length = headers
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .unwrap_or(0);
                    if body.len() >= length {
                        break;
                    }
                }
            }
            let request_text = String::from_utf8_lossy(&request).into_owned();
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
            request_text
        });
        (format!("http://{address}/v1/chat/completions"), task)
    }

    #[tokio::test]
    async fn sends_bearer_prompt_model_and_clipboard_text_then_returns_content() {
        let (endpoint, task) = server(
            "200 OK",
            r#"{"choices":[{"message":{"content":"Corrected text"}}]}"#,
        )
        .await;
        let config = Config {
            endpoint,
            model: "test-model".to_owned(),
            ..Config::default()
        };
        let result = ApiClient::new()
            .unwrap()
            .correct(&config, "secret-token", "input text")
            .await
            .unwrap();
        assert_eq!(result, "Corrected text");
        let request = task.await.unwrap();
        let (headers, body) = request.split_once("\r\n\r\n").unwrap();
        assert!(
            headers
                .to_ascii_lowercase()
                .contains("authorization: bearer secret-token")
        );
        let json: Value = serde_json::from_str(body).unwrap();
        assert_eq!(json["model"], "test-model");
        assert_eq!(json["messages"][1]["content"], "input text");
        assert!(
            json["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("ne traduis jamais")
        );
    }

    #[tokio::test]
    async fn rejects_http_and_malformed_response_without_returning_success() {
        let (endpoint, task) =
            server("401 Unauthorized", r#"{"error":{"message":"bad key"}}"#).await;
        let result = ApiClient::new()
            .unwrap()
            .correct_with_tone(&endpoint, "m", "k", "text", Tone::Editor)
            .await;
        assert!(matches!(result, Err(ApiError::HttpStatus(status)) if status.as_u16() == 401));
        task.await.unwrap();

        let (endpoint, task) = server("200 OK", r#"{"choices":[]}"#).await;
        let result = ApiClient::new()
            .unwrap()
            .correct_with_tone(&endpoint, "m", "k", "text", Tone::Editor)
            .await;
        assert!(matches!(result, Err(ApiError::InvalidResponse)));
        task.await.unwrap();
    }

    #[test]
    fn derives_models_url_from_common_openai_compatible_endpoints() {
        assert_eq!(
            models_endpoint("https://api.groq.com/openai/v1/chat/completions")
                .unwrap()
                .as_str(),
            "https://api.groq.com/openai/v1/models"
        );
        assert_eq!(
            models_endpoint("https://example.test/v1/completions")
                .unwrap()
                .as_str(),
            "https://example.test/v1/models"
        );
        assert_eq!(
            models_endpoint("https://example.test/proxy/models")
                .unwrap()
                .as_str(),
            "https://example.test/proxy/models"
        );
    }

    #[tokio::test]
    async fn fetches_and_sorts_model_ids_from_the_endpoint_api() {
        let (endpoint, task) = server(
            "200 OK",
            r#"{"data":[{"id":"z-model"},{"id":"a-model"},{"id":"a-model"},{"id":"  "}]}"#,
        )
        .await;
        let models = ApiClient::new()
            .unwrap()
            .list_models(&endpoint, Some("secret-token"))
            .await
            .unwrap();

        assert_eq!(models, ["a-model", "z-model"]);
        let request = task.await.unwrap();
        assert!(request.starts_with("GET /v1/models "));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("authorization: bearer secret-token")
        );
    }
}
