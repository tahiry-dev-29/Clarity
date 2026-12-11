use crate::{api::ApiError, application::CorrectionError, config::ConfigError};

pub(super) fn config_error_message(error: &ConfigError) -> &'static str {
    match error {
        ConfigError::InvalidEndpoint => "Saisissez une URL d’API HTTP ou HTTPS valide",
        ConfigError::MissingModel => "Choisissez ou saisissez un modèle",
        ConfigError::AudioOnlyModel => {
            "Ce modèle sert à l’audio; choisissez un modèle de discussion"
        }
        ConfigError::InvalidTone => "Choisissez un ton disponible",
        _ => "Impossible d’enregistrer les paramètres",
    }
}

pub(super) fn correction_error_message(error: &CorrectionError) -> &'static str {
    match error {
        CorrectionError::EmptyClipboard => "Le presse-papiers ne contient pas de texte",
        CorrectionError::Config(ConfigError::AudioOnlyModel) => {
            "Modèle Whisper/audio: choisissez un modèle de discussion puis enregistrez"
        }
        CorrectionError::Config(error) => config_error_message(error),
        CorrectionError::Api(ApiError::MissingApiKey) => "Ajoutez une clé API dans les préférences",
        CorrectionError::Api(ApiError::HttpStatus(status))
            if status.as_u16() == 401 || status.as_u16() == 403 =>
        {
            "La clé API Groq est invalide ou n’a pas accès à ce modèle"
        }
        CorrectionError::Api(ApiError::HttpStatus(status)) if status.as_u16() == 400 => {
            "Groq refuse ce modèle pour la correction de texte; choisissez un modèle de discussion"
        }
        CorrectionError::Api(ApiError::HttpStatus(status)) if status.as_u16() == 404 => {
            "L’URL ou le modèle est introuvable chez Groq"
        }
        CorrectionError::Api(ApiError::HttpStatus(status)) if status.as_u16() == 429 => {
            "Limite d’utilisation Groq atteinte; réessayez plus tard"
        }
        CorrectionError::Api(ApiError::HttpStatus(_)) => "Groq n’a pas pu traiter la demande",
        CorrectionError::Api(ApiError::Request(_)) => "Connexion impossible; vérifiez le réseau",
        CorrectionError::Api(_) => "Réponse de l’API invalide",
        CorrectionError::Clipboard(_) => "Impossible de lire ou modifier le presse-papiers",
        CorrectionError::Keyring(_) => "Impossible de lire GNOME Keyring",
    }
}
