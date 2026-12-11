use crate::{
    api::{ApiClient, ApiError},
    config::{Config, ConfigError},
    keyring,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CorrectionError {
    #[error("Clipboard is empty or does not contain text")]
    EmptyClipboard,
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Api(#[from] ApiError),
    #[error("Could not access the system clipboard")]
    Clipboard(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Could not access GNOME Keyring")]
    Keyring(#[source] Box<dyn std::error::Error + Send + Sync>),
}

pub async fn correct_clipboard() -> Result<(), CorrectionError> {
    let config = Config::load()?;
    config.validate()?;
    let api_key = keyring::load_api_key()
        .await
        .map_err(CorrectionError::Keyring)?
        .ok_or(ApiError::MissingApiKey)?;
    let mut clipboard =
        arboard::Clipboard::new().map_err(|error| CorrectionError::Clipboard(Box::new(error)))?;
    let original = clipboard
        .get_text()
        .map_err(|error| CorrectionError::Clipboard(Box::new(error)))?;
    if original.trim().is_empty() {
        return Err(CorrectionError::EmptyClipboard);
    }
    let corrected = ApiClient::new()?
        .correct(&config, &api_key, &original)
        .await?;
    clipboard
        .set_text(corrected)
        .map_err(|error| CorrectionError::Clipboard(Box::new(error)))?;
    Ok(())
}
