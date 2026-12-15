use super::*;
use super::{
    messages::{config_error_message, correction_error_message},
    model_fetch::fetch_models,
};
use crate::{config::Config, keyring, tone::Tone};
use std::{cell::RefCell, rc::Rc};

pub(super) struct ActionEventContext {
    pub(super) save: gtk::Button,
    pub(super) remove_key: gtk::Button,
    pub(super) correct: gtk::Button,
    pub(super) endpoint: adw::EntryRow,
    pub(super) api_key: adw::PasswordEntryRow,
    pub(super) model_selector: gtk::ComboBoxText,
    pub(super) model_entry: gtk::Entry,
    pub(super) model_row: adw::ActionRow,
    pub(super) status: gtk::Label,
    pub(super) tone_selector: adw::ComboRow,
    pub(super) shortcut_value: Rc<RefCell<String>>,
    pub(super) runtime: Handle,
    pub(super) model_request: Rc<Cell<u64>>,
}

pub(super) fn setup_action_events(context: ActionEventContext) {
    let ActionEventContext {
        save,
        remove_key,
        correct,
        endpoint,
        api_key,
        model_selector,
        model_entry,
        model_row,
        status,
        tone_selector,
        shortcut_value,
        runtime,
        model_request,
    } = context;
    let shortcut_value = shortcut_value.clone();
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
                .get(tone_selector.selected() as usize)
                .copied()
                .unwrap_or(Tone::Editor);
            let new_config = Config {
                endpoint: endpoint.text().trim().to_owned(),
                model: model_entry.text().trim().to_owned(),
                tone: selected_tone.display_name().to_owned(),
                shortcut: shortcut_value.borrow().clone(),
            };
            if let Err(error) = new_config.save() {
                show_status(&key_status, config_error_message(&error));
                button.set_sensitive(true);
                return;
            }

            let secret = api_key.text().to_string();
            if secret.is_empty() {
                show_status(&key_status, "Paramètres enregistrés");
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
                        show_status(
                            &status,
                            "Paramètres enregistrés; clé protégée dans GNOME Keyring",
                        );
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
                    _ => show_status(
                        &status,
                        "Impossible d’enregistrer la clé dans GNOME Keyring",
                    ),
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
                    Ok(Ok(())) => show_status(&status, "Clé supprimée de GNOME Keyring"),
                    _ => show_status(&status, "Impossible de supprimer la clé de GNOME Keyring"),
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
            show_status(&correct_status, "Correction en cours…");
            let (sender, receiver) = tokio::sync::oneshot::channel();
            correct_runtime.spawn(async move {
                let _ = sender.send(crate::application::correct_clipboard().await);
            });
            let status = correct_status.clone();
            let button = button.clone();
            glib::MainContext::default().spawn_local(async move {
                match receiver.await {
                    Ok(Ok(())) => {
                        show_status(&status, "Texte corrigé et copié");
                        let _ = notify_rust::Notification::new()
                            .summary("Clarity")
                            .body(crate::language::text(
                                "Texte corrigé et copié",
                                "Text corrected and copied",
                            ))
                            .show();
                    }
                    Ok(Err(error)) => {
                        let message = correction_error_message(&error);
                        show_status(&status, message);
                        let _ = notify_rust::Notification::new()
                            .summary("Clarity")
                            .body(crate::language::translate(message).as_str())
                            .show();
                    }
                    Err(_) => {
                        let message = crate::language::text(
                            "La correction a été interrompue",
                            "Correction was interrupted",
                        );
                        show_status(&status, message);
                        let _ = notify_rust::Notification::new()
                            .summary("Clarity")
                            .body(message)
                            .show();
                    }
                }
                button.set_sensitive(true);
            });
        });
    }
}
