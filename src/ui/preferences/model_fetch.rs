use crate::{
    api::{ApiClient, ApiError},
    config::is_audio_only_model,
    keyring,
};
use adw::prelude::*;
use gtk::glib;
use std::{cell::Cell, rc::Rc};
use tokio::runtime::Handle;

pub(super) enum ModelFetchError {
    Keyring,
    Api(ApiError),
}

pub(super) fn fetch_models(
    endpoint: String,
    entered_key: String,
    runtime: Handle,
    selector: gtk::ComboBoxText,
    model_entry: gtk::Entry,
    model_row: adw::ActionRow,
    request_number: Rc<Cell<u64>>,
) {
    let current = model_entry.text().to_string();
    let request = request_number.get().wrapping_add(1);
    request_number.set(request);
    if crate::api::models_endpoint(&endpoint).is_err() {
        selector.set_sensitive(true);
        model_row.set_subtitle(crate::language::text(
            "Saisissez une URL d’API valide",
            "Enter a valid API URL",
        ));
        return;
    }

    selector.set_sensitive(false);
    model_row.set_subtitle(crate::language::text(
        "Chargement des modèles depuis l’API…",
        "Loading models from API…",
    ));
    let (sender, receiver) = tokio::sync::oneshot::channel();
    runtime.spawn(async move {
        let result = async {
            let key = if entered_key.trim().is_empty() {
                keyring::load_api_key()
                    .await
                    .map_err(|_| ModelFetchError::Keyring)?
            } else {
                Some(entered_key)
            };
            ApiClient::new()
                .map_err(ModelFetchError::Api)?
                .list_models(&endpoint, key.as_deref())
                .await
                .map_err(ModelFetchError::Api)
        }
        .await;
        let _ = sender.send(result);
    });

    glib::MainContext::default().spawn_local(async move {
        let result = receiver.await.unwrap_or(Err(ModelFetchError::Keyring));
        if request_number.get() != request {
            return;
        }

        selector.set_sensitive(true);
        match result {
            Ok(models) => {
                let models = models
                    .into_iter()
                    .filter(|model| !is_audio_only_model(model))
                    .collect::<Vec<_>>();
                selector.remove_all();
                for model in &models {
                    selector.append(Some(model), model);
                }

                if is_audio_only_model(&current) {
                    model_entry.set_text("");
                }
                if models.is_empty() {
                    model_row.set_subtitle(crate::language::text(
                        "Aucun modèle de discussion; saisissez un identifiant compatible",
                        "No chat models found; enter a compatible model ID",
                    ));
                    return;
                }

                if models.iter().any(|model| model == current.trim()) {
                    selector.set_active_id(Some(current.trim()));
                } else if !current.trim().is_empty() && !is_audio_only_model(&current) {
                    model_entry.set_text(&current);
                }
                let count = models.len();
                if is_audio_only_model(&current) {
                    model_row.set_subtitle(crate::language::text(
                        "Modèle audio retiré; choisissez un modèle de discussion",
                        "Audio model removed; choose a chat model",
                    ));
                } else {
                    let message = crate::language::text(
                        "{count} modèles disponibles",
                        "{count} models available",
                    )
                    .replace("{count}", &count.to_string());
                    model_row.set_subtitle(&message);
                }
            }
            Err(error) => {
                model_row.set_subtitle(&crate::language::translate(model_fetch_error_message(
                    &error,
                )));
            }
        }
    });
}

fn model_fetch_error_message(error: &ModelFetchError) -> &'static str {
    match error {
        ModelFetchError::Keyring => "Clé API absente ou inaccessible dans GNOME Keyring",
        ModelFetchError::Api(ApiError::HttpStatus(status))
            if status.as_u16() == 401 || status.as_u16() == 403 =>
        {
            "Clé API requise ou refusée"
        }
        ModelFetchError::Api(ApiError::HttpStatus(status)) if status.as_u16() == 404 => {
            "Catalogue indisponible; saisissez un identifiant de modèle"
        }
        ModelFetchError::Api(ApiError::HttpStatus(_)) => "L’API a refusé la liste des modèles",
        ModelFetchError::Api(ApiError::Request(_)) => {
            "Connexion impossible; vérifiez l’URL et le réseau"
        }
        ModelFetchError::Api(ApiError::InvalidModelsResponse) => {
            "La réponse de l’API ne contient pas de liste de modèles"
        }
        ModelFetchError::Api(ApiError::InvalidEndpoint) => "Saisissez une URL d’API valide",
        ModelFetchError::Api(_) => "Impossible de charger les modèles",
    }
}
