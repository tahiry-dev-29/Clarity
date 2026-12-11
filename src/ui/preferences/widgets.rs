use crate::{
    config::{Config, is_audio_only_model},
    tone::Tone,
};
use adw::prelude::*;

pub(super) fn build_tone_selector(current: Tone) -> adw::ComboRow {
    let model = gtk::StringList::new(&Tone::ALL.map(Tone::display_name));
    let selected = Tone::ALL
        .iter()
        .position(|tone| *tone == current)
        .unwrap_or(0) as u32;
    adw::ComboRow::builder()
        .title(crate::language::text("Ton", "Tone"))
        .model(&model)
        .selected(selected)
        .build()
}

pub(super) fn accelerator_label(accelerator: &str) -> String {
    gtk::accelerator_parse(accelerator)
        .map(|(key, modifiers)| gtk::accelerator_get_label(key, modifiers).to_string())
        .unwrap_or_else(|| accelerator.to_owned())
}

pub(super) struct ConnectionWidgets {
    pub(super) endpoint: adw::EntryRow,
    pub(super) api_key: adw::PasswordEntryRow,
    pub(super) remove_key: gtk::Button,
    pub(super) model_row: adw::ActionRow,
    pub(super) model_selector: gtk::ComboBoxText,
    pub(super) model_entry: gtk::Entry,
    pub(super) refresh_models: gtk::Button,
}

pub(super) fn build_connection_settings(
    page: &adw::PreferencesPage,
    config: &Config,
) -> ConnectionWidgets {
    let connection = adw::PreferencesGroup::builder()
        .title(crate::language::text("API de correction", "Correction API"))
        .build();
    page.add(&connection);

    let endpoint = adw::EntryRow::builder()
        .title(crate::language::text("URL de l’API", "API URL"))
        .text(config.endpoint.as_str())
        .build();
    endpoint.set_input_purpose(gtk::InputPurpose::Url);
    connection.add(&endpoint);

    let api_key = adw::PasswordEntryRow::builder()
        .title(crate::language::text("Clé API", "API key"))
        .build();
    api_key.set_input_purpose(gtk::InputPurpose::Password);
    let remove_key = gtk::Button::from_icon_name("user-trash-symbolic");
    remove_key.add_css_class("flat");
    remove_key.set_tooltip_text(Some(crate::language::text(
        "Supprimer la clé enregistrée",
        "Remove saved API key",
    )));
    remove_key.update_property(&[gtk::accessible::Property::Label(crate::language::text(
        "Supprimer la clé enregistrée",
        "Remove saved API key",
    ))]);
    api_key.add_suffix(&remove_key);
    connection.add(&api_key);

    let model_row = adw::ActionRow::builder()
        .title(crate::language::text("Modèle", "Model"))
        .subtitle(if is_audio_only_model(&config.model) {
            crate::language::text(
                "Ce modèle sert à l’audio; choisissez un modèle de texte",
                "This model is for audio; choose a text model",
            )
        } else {
            crate::language::text("Chargement des modèles…", "Loading models…")
        })
        .build();
    let model_selector = gtk::ComboBoxText::with_entry();
    model_selector.set_hexpand(true);
    let model_entry = model_selector
        .child()
        .and_downcast::<gtk::Entry>()
        .expect("editable model selector must contain an entry");
    model_entry.set_placeholder_text(Some(crate::language::text(
        "Choisir un modèle de texte",
        "Choose a text model",
    )));
    if !config.model.trim().is_empty() {
        if !is_audio_only_model(&config.model) {
            model_selector.append(Some(&config.model), &config.model);
            model_selector.set_active_id(Some(&config.model));
        }
        model_entry.set_text(&config.model);
    }
    {
        let row = model_row.clone();
        model_entry.connect_changed(move |entry| {
            if is_audio_only_model(entry.text().as_str()) {
                row.set_subtitle(crate::language::text(
                    "Ce modèle sert à l’audio; choisissez un modèle de texte",
                    "This model is for audio; choose a text model",
                ));
            } else if !entry.text().trim().is_empty() {
                row.set_subtitle(crate::language::text(
                    "Enregistrez pour appliquer ce modèle",
                    "Save to apply this model",
                ));
            }
        });
    }
    model_row.add_suffix(&model_selector);
    let refresh_models = gtk::Button::from_icon_name("view-refresh-symbolic");
    refresh_models.add_css_class("flat");
    refresh_models.set_tooltip_text(Some(crate::language::text(
        "Recharger les modèles",
        "Reload models",
    )));
    refresh_models.update_property(&[gtk::accessible::Property::Label(crate::language::text(
        "Recharger les modèles",
        "Reload models",
    ))]);
    refresh_models.set_valign(gtk::Align::Center);
    model_row.add_suffix(&refresh_models);
    model_row.set_activatable_widget(Some(&model_selector));
    connection.add(&model_row);

    ConnectionWidgets {
        endpoint,
        api_key,
        remove_key,
        model_row,
        model_selector,
        model_entry,
        refresh_models,
    }
}
