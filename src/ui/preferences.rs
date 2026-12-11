use crate::{
    api::{ApiClient, ApiError},
    application::CorrectionError,
    config::{Config, ConfigError},
    keyring,
    tone::Tone,
};
use adw::prelude::*;
use gtk::glib;
use std::{cell::Cell, rc::Rc, time::Duration};
use tokio::runtime::Handle;

enum ModelFetchError {
    Keyring,
    Api(ApiError),
}

pub fn show(application: &adw::Application, runtime: Handle) {
    let config = Config::load().unwrap_or_default();
    let window = adw::PreferencesWindow::builder()
        .application(application)
        .title("Préférences de Clarity")
        .default_width(720)
        .default_height(720)
        .build();
    let page = adw::PreferencesPage::builder()
        .title("Correction du texte")
        .description("Choisissez l’API, le modèle et le ton utilisés par Clarity.")
        .build();
    window.add(&page);

    let connection = adw::PreferencesGroup::builder()
        .title("Connexion")
        .description("Clarity charge les modèles depuis l’URL de l’API.")
        .build();
    page.add(&connection);

    let endpoint = adw::EntryRow::builder()
        .title("URL de l’API")
        .text(config.endpoint.as_str())
        .build();
    endpoint.set_input_purpose(gtk::InputPurpose::Url);
    connection.add(&endpoint);

    let api_key = adw::PasswordEntryRow::builder().title("Clé API").build();
    api_key.set_input_purpose(gtk::InputPurpose::Password);
    connection.add(&api_key);

    let model_group = adw::PreferencesGroup::builder()
        .title("Modèle")
        .description("Choisissez un modèle découvert ou saisissez son identifiant.")
        .build();
    page.add(&model_group);

    let model_row = adw::ActionRow::builder()
        .title("Modèle de correction")
        .subtitle("Chargement des modèles…")
        .build();
    let model_selector = gtk::ComboBoxText::with_entry();
    model_selector.set_hexpand(true);
    let model_entry = model_selector
        .child()
        .and_downcast::<gtk::Entry>()
        .expect("editable model selector must contain an entry");
    model_entry.set_placeholder_text(Some("Choisir ou saisir un modèle"));
    if !config.model.trim().is_empty() {
        model_selector.append(Some(&config.model), &config.model);
        model_selector.set_active_id(Some(&config.model));
        model_entry.set_text(&config.model);
    }
    model_row.add_suffix(&model_selector);
    let refresh_models = gtk::Button::with_label("Actualiser");
    refresh_models.set_valign(gtk::Align::Center);
    model_row.add_suffix(&refresh_models);
    model_row.set_activatable_widget(Some(&model_selector));
    model_group.add(&model_row);

    let tone_group = adw::PreferencesGroup::builder()
        .title("Ton")
        .description("Le texte corrigé conserve la langue d’origine.")
        .build();
    page.add(&tone_group);
    let tone_model = gtk::StringList::new(&Tone::ALL.map(Tone::display_name));
    let tone = gtk::DropDown::new(Some(tone_model), None::<gtk::Expression>);
    tone.set_selected(
        Tone::ALL
            .iter()
            .position(|item| item.display_name() == config.tone)
            .unwrap_or(0) as u32,
    );
    let tone_row = adw::ActionRow::builder()
        .title("Style de correction")
        .build();
    tone_row.add_suffix(&tone);
    tone_row.set_activatable_widget(Some(&tone));
    tone_group.add(&tone_row);

    let shortcut_group = adw::PreferencesGroup::builder()
        .title("Raccourci clavier")
        .description("Déclencher la correction depuis n’importe quelle application.")
        .build();
    page.add(&shortcut_group);
    let shortcut_row = adw::ActionRow::builder()
        .title("Raccourci global")
        .subtitle(config.shortcut.clone())
        .build();
    let shortcut_button = gtk::Button::with_label("Modifier");
    shortcut_button.set_valign(gtk::Align::Center);
    shortcut_row.add_suffix(&shortcut_button);
    shortcut_group.add(&shortcut_row);
    let shortcut_value = Rc::new(std::cell::RefCell::new(config.shortcut.clone()));
    {
        let value = shortcut_value.clone();
        let row = shortcut_row.clone();
        shortcut_button.connect_clicked(move |_| {
            let dialog = gtk::Window::builder()
                .title("Saisir le raccourci")
                .modal(true)
                .default_width(320)
                .build();
            let label = gtk::Label::new(Some("Appuyez sur la combinaison de touches souhaitée"));
            dialog.set_child(Some(&label));
            let controller = gtk::EventControllerKey::new();
            let dialog_close = dialog.clone();
            let row = row.clone();
            let value = value.clone();
            controller.connect_key_pressed(move |_, key, _, modifiers| {
                let trigger = gtk::accelerator_name(key, modifiers);
                if trigger.is_empty() {
                    return glib::Propagation::Proceed;
                }
                *value.borrow_mut() = trigger.to_string();
                row.set_subtitle(&trigger);
                dialog_close.close();
                glib::Propagation::Stop
            });
            dialog.add_controller(controller);
            dialog.present();
        });
    }

    let key_group = adw::PreferencesGroup::builder()
        .title("Clé API")
        .description("La clé est conservée dans le trousseau GNOME, jamais dans le fichier de configuration.")
        .build();
    page.add(&key_group);
    let remove_key = gtk::Button::with_label("Supprimer la clé enregistrée");
    remove_key.add_css_class("destructive-action");
    let remove_key_row = adw::ActionRow::builder()
        .title("Trousseau GNOME")
        .subtitle("Enregistrer une nouvelle clé dans le champ de connexion")
        .build();
    remove_key_row.add_suffix(&remove_key);
    key_group.add(&remove_key_row);

    let actions = adw::PreferencesGroup::new();
    page.add(&actions);
    let action_buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    action_buttons.set_halign(gtk::Align::End);
    let save = gtk::Button::with_label("Enregistrer");
    save.set_tooltip_text(Some("Enregistrer l’API, le modèle et le ton"));
    let correct = gtk::Button::with_label("Corriger le presse-papiers");
    correct.add_css_class("suggested-action");
    action_buttons.append(&save);
    action_buttons.append(&correct);
    actions.add(&action_buttons);

    let status = gtk::Label::new(Some("Prêt à corriger"));
    status.set_wrap(true);
    status.set_xalign(0.0);
    status.set_halign(gtk::Align::Start);
    status.add_css_class("dim-label");
    actions.add(&status);
    window.set_default_widget(Some(&save));

    let model_request = Rc::new(Cell::new(0_u64));
    let debounce_request = Rc::new(Cell::new(0_u64));
    {
        let api_key = api_key.clone();
        let model_selector = model_selector.clone();
        let model_entry = model_entry.clone();
        let model_row = model_row.clone();
        let runtime = runtime.clone();
        let model_request = model_request.clone();
        let debounce_request = debounce_request.clone();
        endpoint.connect_changed(move |entry| {
            let request = debounce_request.get().wrapping_add(1);
            debounce_request.set(request);
            let value = entry.text().to_string();
            let watched_endpoint = entry.clone();
            let api_key = api_key.clone();
            let model_selector = model_selector.clone();
            let model_entry = model_entry.clone();
            let model_row = model_row.clone();
            let runtime = runtime.clone();
            let model_request = model_request.clone();
            let debounce_request = debounce_request.clone();
            glib::timeout_add_local_once(Duration::from_millis(550), move || {
                if debounce_request.get() == request && watched_endpoint.text().as_str() == value {
                    fetch_models(
                        value,
                        api_key.text().to_string(),
                        runtime,
                        model_selector,
                        model_entry,
                        model_row,
                        model_request,
                    );
                }
            });
        });
    }

    {
        let endpoint = endpoint.clone();
        let api_key = api_key.clone();
        let model_selector = model_selector.clone();
        let model_entry = model_entry.clone();
        let model_row = model_row.clone();
        let runtime = runtime.clone();
        let model_request = model_request.clone();
        refresh_models.connect_clicked(move |_| {
            fetch_models(
                endpoint.text().to_string(),
                api_key.text().to_string(),
                runtime.clone(),
                model_selector.clone(),
                model_entry.clone(),
                model_row.clone(),
                model_request.clone(),
            );
        });
    }

    {
        let endpoint = endpoint.clone();
        let api_key = api_key.clone();
        let model_selector = model_selector.clone();
        let model_entry = model_entry.clone();
        let model_row = model_row.clone();
        let runtime = runtime.clone();
        let model_request = model_request.clone();
        let focus = gtk::EventControllerFocus::new();
        let focused_api_key = api_key.clone();
        focus.connect_leave(move |_| {
            fetch_models(
                endpoint.text().to_string(),
                focused_api_key.text().to_string(),
                runtime.clone(),
                model_selector.clone(),
                model_entry.clone(),
                model_row.clone(),
                model_request.clone(),
            );
        });
        api_key.add_controller(focus);
    }

    {
        let endpoint = endpoint.clone();
        let api_key = api_key.clone();
        let model_selector = model_selector.clone();
        let model_entry = model_entry.clone();
        let model_row = model_row.clone();
        let runtime = runtime.clone();
        let model_request = model_request.clone();
        let key_status = status.clone();
        save.connect_clicked(move |button| {
            button.set_sensitive(false);
            let selected_tone = Tone::ALL
                .get(tone.selected() as usize)
                .copied()
                .unwrap_or(Tone::Editor);
            let new_config = Config {
                endpoint: endpoint.text().trim().to_owned(),
                model: model_entry.text().trim().to_owned(),
                tone: selected_tone.display_name().to_owned(),
                shortcut: shortcut_value.borrow().clone(),
            };
            if let Err(error) = new_config.save() {
                key_status.set_text(config_error_message(&error));
                button.set_sensitive(true);
                return;
            }

            let secret = api_key.text().to_string();
            if secret.is_empty() {
                key_status.set_text("Paramètres enregistrés");
                button.set_sensitive(true);
                return;
            }

            let (sender, receiver) = tokio::sync::oneshot::channel();
            let secret_to_save = secret.clone();
            runtime.spawn(async move {
                let _ = sender.send(keyring::store_api_key(&secret_to_save).await);
            });
            let status = key_status.clone();
            let button = button.clone();
            let endpoint = endpoint.clone();
            let secret_entry = api_key.clone();
            let model_selector = model_selector.clone();
            let model_entry = model_entry.clone();
            let model_row = model_row.clone();
            let runtime = runtime.clone();
            let model_request = model_request.clone();
            glib::MainContext::default().spawn_local(async move {
                match receiver.await {
                    Ok(Ok(())) => {
                        status.set_text("Paramètres enregistrés; clé protégée dans GNOME Keyring");
                        secret_entry.set_text("");
                        fetch_models(
                            endpoint.text().to_string(),
                            secret,
                            runtime,
                            model_selector,
                            model_entry,
                            model_row,
                            model_request,
                        );
                    }
                    _ => status.set_text("Impossible d’enregistrer la clé dans GNOME Keyring"),
                }
                button.set_sensitive(true);
            });
        });
    }

    {
        let remove_status = status.clone();
        let runtime = runtime.clone();
        remove_key.connect_clicked(move |button| {
            button.set_sensitive(false);
            let (sender, receiver) = tokio::sync::oneshot::channel();
            runtime.spawn(async move {
                let _ = sender.send(keyring::delete_api_key().await);
            });
            let status = remove_status.clone();
            let button = button.clone();
            glib::MainContext::default().spawn_local(async move {
                match receiver.await {
                    Ok(Ok(())) => status.set_text("Clé supprimée de GNOME Keyring"),
                    _ => status.set_text("Impossible de supprimer la clé de GNOME Keyring"),
                }
                button.set_sensitive(true);
            });
        });
    }

    {
        let correct_status = status.clone();
        let correct_runtime = runtime.clone();
        correct.connect_clicked(move |button| {
            button.set_sensitive(false);
            correct_status.set_text("Correction en cours…");
            let (sender, receiver) = tokio::sync::oneshot::channel();
            correct_runtime.spawn(async move {
                let _ = sender.send(crate::application::correct_clipboard().await);
            });
            let status = correct_status.clone();
            let button = button.clone();
            glib::MainContext::default().spawn_local(async move {
                match receiver.await {
                    Ok(Ok(())) => {
                        status.set_text("Texte corrigé et copié");
                        let _ = notify_rust::Notification::new()
                            .summary("Clarity")
                            .body("Texte corrigé et copié")
                            .show();
                    }
                    Ok(Err(error)) => status.set_text(correction_error_message(&error)),
                    Err(_) => status.set_text("La correction a été interrompue"),
                }
                button.set_sensitive(true);
            });
        });
    }

    window.present();
    fetch_models(
        endpoint.text().to_string(),
        api_key.text().to_string(),
        runtime,
        model_selector,
        model_entry,
        model_row,
        model_request,
    );
}

fn fetch_models(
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
        model_row.set_subtitle("Saisissez une URL d’API valide");
        return;
    }

    selector.set_sensitive(false);
    model_row.set_subtitle("Chargement des modèles depuis l’API…");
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
            Ok(models) if models.is_empty() => {
                model_row.set_subtitle("Aucun modèle renvoyé; saisissez un identifiant");
            }
            Ok(models) => {
                selector.remove_all();
                for model in &models {
                    selector.append(Some(model), model);
                }
                if models.iter().any(|model| model == current.trim()) {
                    selector.set_active_id(Some(current.trim()));
                } else if current.trim().is_empty() {
                    selector.set_active_id(models.first().map(String::as_str));
                } else {
                    model_entry.set_text(&current);
                }
                let count = models.len();
                model_row.set_subtitle(&format!(
                    "{count} modèle{} disponible{}",
                    if count > 1 { "s" } else { "" },
                    if count > 1 { "s" } else { "" }
                ));
            }
            Err(error) => {
                model_row.set_subtitle(model_fetch_error_message(&error));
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

fn config_error_message(error: &ConfigError) -> &'static str {
    match error {
        ConfigError::InvalidEndpoint => "Saisissez une URL d’API HTTP ou HTTPS valide",
        ConfigError::MissingModel => "Choisissez ou saisissez un modèle",
        ConfigError::InvalidTone => "Choisissez un ton disponible",
        _ => "Impossible d’enregistrer les paramètres",
    }
}

fn correction_error_message(error: &CorrectionError) -> &'static str {
    match error {
        CorrectionError::EmptyClipboard => "Le presse-papiers ne contient pas de texte",
        CorrectionError::Config(error) => config_error_message(error),
        CorrectionError::Api(ApiError::MissingApiKey) => "Ajoutez une clé API dans les préférences",
        CorrectionError::Api(ApiError::HttpStatus(status))
            if status.as_u16() == 401 || status.as_u16() == 403 =>
        {
            "La clé API a été refusée"
        }
        CorrectionError::Api(ApiError::HttpStatus(_)) => "L’API n’a pas pu corriger ce texte",
        CorrectionError::Api(ApiError::Request(_)) => "Connexion impossible; vérifiez le réseau",
        CorrectionError::Api(_) => "Réponse de l’API invalide",
        CorrectionError::Clipboard(_) => "Impossible de lire ou modifier le presse-papiers",
        CorrectionError::Keyring(_) => "Impossible de lire GNOME Keyring",
    }
}
