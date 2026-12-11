use super::ApiError;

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
