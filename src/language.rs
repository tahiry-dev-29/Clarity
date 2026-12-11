use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Language {
    French,
    English,
}

fn system_language() -> Language {
    static LANGUAGE: OnceLock<Language> = OnceLock::new();
    *LANGUAGE.get_or_init(|| {
        let locale = std::env::var("LC_ALL")
            .ok()
            .filter(|value| !value.is_empty())
            .or_else(|| std::env::var("LC_MESSAGES").ok())
            .or_else(|| std::env::var("LANGUAGE").ok())
            .or_else(|| std::env::var("LANG").ok())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if locale.starts_with("fr") {
            Language::French
        } else {
            Language::English
        }
    })
}

pub fn text(french: &'static str, english: &'static str) -> &'static str {
    if system_language() == Language::French {
        french
    } else {
        english
    }
}

pub fn translate(message: &str) -> String {
    if system_language() == Language::French {
        return message.to_owned();
    }
    match message {
        "Paramètres enregistrés" => "Settings saved",
        "Paramètres enregistrés; clé protégée dans GNOME Keyring" => {
            "Settings saved. API key stored in GNOME Keyring."
        }
        "Impossible d’enregistrer la clé dans GNOME Keyring" => {
            "Could not save the API key. Check that GNOME Keyring is available."
        }
        "Clé supprimée de GNOME Keyring" => "API key removed from GNOME Keyring",
        "Impossible de supprimer la clé de GNOME Keyring" => {
            "Could not remove the API key. Check that GNOME Keyring is available."
        }
        "Correction en cours…" => "Correcting…",
        "Texte corrigé et copié" => "Text corrected and copied",
        "La correction a été interrompue" => "Correction was interrupted",
        "Saisissez une URL d’API HTTP ou HTTPS valide" => "Enter a valid HTTP or HTTPS API URL",
        "Choisissez ou saisissez un modèle" => "Choose or enter a model",
        "Ce modèle sert à l’audio; choisissez un modèle de discussion" => {
            "This model is for audio; choose a text model"
        }
        "Choisissez un ton disponible" => "Choose an available tone",
        "Impossible d’enregistrer les paramètres" => "Could not save settings",
        "Le presse-papiers ne contient pas de texte" => {
            "Copy some text to the clipboard, then try again."
        }
        "Ajoutez une clé API dans les préférences" => "Add an API key in Preferences",
        "La clé API Groq est invalide ou n’a pas accès à ce modèle" => {
            "Groq rejected the API key. Check the key and model in Preferences."
        }
        "Connexion impossible; vérifiez le réseau" => {
            "Could not connect. Check your network and try again."
        }
        "Réponse de l’API invalide" => "Invalid API response",
        "Impossible de lire ou modifier le presse-papiers" => {
            "Could not read or update the clipboard"
        }
        "Impossible de lire GNOME Keyring" => "Could not access GNOME Keyring",
        "Modèle Whisper/audio: choisissez un modèle de discussion puis enregistrez" => {
            "Choose a chat model in Preferences, then save your settings."
        }
        "Groq refuse ce modèle pour la correction de texte; choisissez un modèle de discussion" => {
            "Groq cannot use this model for text correction. Choose a chat model in Preferences."
        }
        "L’URL ou le modèle est introuvable chez Groq" => {
            "Groq could not find this URL or model. Check the API URL and model in Preferences."
        }
        "Limite d’utilisation Groq atteinte; réessayez plus tard" => {
            "Groq usage limit reached. Try again later."
        }
        "Groq n’a pas pu traiter la demande" => "Groq could not process the request",
        "Appuyez sur une combinaison de touches" => "Press a key combination",
        "Raccourci global activé." => "Global shortcut enabled.",
        "Raccourci global indisponible : vérifiez les paramètres GNOME." => {
            "Global shortcut unavailable: check GNOME settings."
        }
        "Icône tray indisponible dans cette session." => "Tray icon unavailable in this session.",
        "Correction impossible. Vérifiez les paramètres." => {
            "Could not correct the text. Check your settings and try again."
        }
        "Saisissez une URL d’API valide" => "Enter a valid API URL",
        "Chargement des modèles depuis l’API…" => "Loading models from API…",
        "Aucun modèle de discussion; saisissez un identifiant compatible" => {
            "No chat models found; enter a compatible model ID"
        }
        "Modèle audio retiré; choisissez un modèle de discussion" => {
            "Audio model removed; choose a chat model"
        }
        "Clé API absente ou inaccessible dans GNOME Keyring" => {
            "API key not found. Add it in Preferences or unlock GNOME Keyring."
        }
        "Clé API requise ou refusée" => "API key required or rejected",
        "Catalogue indisponible; saisissez un identifiant de modèle" => {
            "Model list unavailable; enter a model ID"
        }
        "L’API a refusé la liste des modèles" => "The API rejected the model list request",
        "Connexion impossible; vérifiez l’URL et le réseau" => {
            "Could not connect. Check the API URL and your network."
        }
        "La réponse de l’API ne contient pas de liste de modèles" => {
            "The API response does not contain a model list"
        }
        "Impossible de charger les modèles" => {
            "Could not load models. Check the API URL and key, then try again."
        }
        "API de correction" => "Correction API",
        "URL de l’API" => "API URL",
        "Clé API" => "API key",
        "Modèle" => "Model",
        "Ton" => "Tone",
        "Enregistrer l’API, le modèle et le ton" => "Save API, model, and tone",
        "Supprimer la clé enregistrée" => "Remove saved API key",
        "Recharger les modèles" => "Reload models",
        "Choisir un modèle de texte" => "Choose a text model",
        "Chargement des modèles…" => "Loading models…",
        "Enregistrez pour appliquer ce modèle" => "Save to apply this model",
        _ => message,
    }
    .to_owned()
}
