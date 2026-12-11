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
            .contains("original language")
    );
}

#[tokio::test]
async fn rejects_http_and_malformed_response_without_returning_success() {
    let (endpoint, task) = server("401 Unauthorized", r#"{"error":{"message":"bad key"}}"#).await;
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
