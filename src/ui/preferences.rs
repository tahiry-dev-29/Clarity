use crate::{config::Config, tone::Tone};
use adw::prelude::*;
use gtk::glib;
use std::{cell::Cell, rc::Rc};
use tokio::runtime::Handle;

pub fn show(application: &adw::Application, runtime: Handle) {
    let config = Config::load().unwrap_or_default();
    let (default_width, default_height) = preferences_window_size();
    let window = adw::PreferencesWindow::builder()
        .application(application)
        .icon_name("clarity")
        .title(crate::language::text(
            "Préférences de Clarity",
            "Clarity Preferences",
        ))
        .search_enabled(false)
        .default_width(default_width)
        .default_height(default_height)
        .resizable(true)
        .build();
    let page = adw::PreferencesPage::builder()
        .title(crate::language::text(
            "Correction du texte",
            "Text correction",
        ))
        .build();
    window.add(&page);

    let connection = widgets::build_connection_settings(&page, &config);
    let endpoint = connection.endpoint.clone();
    let api_key = connection.api_key.clone();
    let remove_key = connection.remove_key.clone();
    let model_row = connection.model_row.clone();
    let model_selector = connection.model_selector.clone();
    let model_entry = connection.model_entry.clone();

    let selected_tone = Tone::ALL
        .iter()
        .copied()
        .find(|tone| tone.matches_display_name(&config.tone))
        .unwrap_or(Tone::Editor);
    let tone_selector = widgets::build_tone_selector(selected_tone);
    let tone_group = adw::PreferencesGroup::new();
    tone_group.add(&tone_selector);
    page.add(&tone_group);

    let shortcut_group = adw::PreferencesGroup::builder()
        .title(crate::language::text("Raccourci", "Shortcut"))
        .build();
    page.add(&shortcut_group);
    let shortcut_row = adw::ActionRow::builder()
        .title(crate::language::text("Raccourci global", "Global shortcut"))
        .subtitle(widgets::accelerator_label(&config.shortcut))
        .build();
    let shortcut_button = gtk::Button::with_label(crate::language::text("Modifier", "Change"));
    shortcut_button.set_valign(gtk::Align::Center);
    shortcut_row.add_suffix(&shortcut_button);
    shortcut_group.add(&shortcut_row);
    let shortcut_value = Rc::new(std::cell::RefCell::new(config.shortcut.clone()));
    let capturing_shortcut = Rc::new(Cell::new(false));
    {
        let value = shortcut_value.clone();
        let row = shortcut_row.clone();
        let capturing = capturing_shortcut.clone();
        shortcut_button.connect_clicked(move |button| {
            if capturing.get() {
                capturing.set(false);
                button.set_label(crate::language::text("Modifier", "Change"));
                row.set_subtitle(&widgets::accelerator_label(&value.borrow()));
                return;
            }
            capturing.set(true);
            button.set_label(crate::language::text("Annuler", "Cancel"));
            row.set_subtitle(crate::language::text(
                "Appuyez sur une combinaison de touches",
                "Press a key combination",
            ));
            row.grab_focus();
        });
    }
    let shortcut_capture = gtk::EventControllerKey::new();
    shortcut_capture.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let capturing = capturing_shortcut.clone();
        let value = shortcut_value.clone();
        let row = shortcut_row.clone();
        let button = shortcut_button.clone();
        shortcut_capture.connect_key_pressed(move |_, key, _, modifiers| {
            if !capturing.get() {
                return glib::Propagation::Proceed;
            }
            if key == gtk::gdk::Key::Escape {
                capturing.set(false);
                button.set_label(crate::language::text("Modifier", "Change"));
                row.set_subtitle(&widgets::accelerator_label(&value.borrow()));
                return glib::Propagation::Stop;
            }
            if !gtk::accelerator_valid(key, modifiers) {
                return glib::Propagation::Stop;
            }
            let trigger = gtk::accelerator_name(key, modifiers);
            *value.borrow_mut() = trigger.to_string();
            row.set_subtitle(&widgets::accelerator_label(&trigger));
            button.set_label(crate::language::text("Modifier", "Change"));
            capturing.set(false);
            glib::Propagation::Stop
        });
    }
    window.add_controller(shortcut_capture);

    let actions = adw::PreferencesGroup::new();
    page.add(&actions);
    let action_buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    action_buttons.set_halign(gtk::Align::End);
    let save = gtk::Button::with_label(crate::language::text("Enregistrer", "Save"));
    save.set_tooltip_text(Some(crate::language::text(
        "Enregistrer l’API, le modèle et le ton",
        "Save API, model, and tone",
    )));
    let correct = gtk::Button::with_label(crate::language::text(
        "Corriger le presse-papiers",
        "Correct clipboard",
    ));
    correct.add_css_class("suggested-action");
    action_buttons.append(&save);
    action_buttons.append(&correct);
    actions.add(&action_buttons);

    let status = gtk::Label::new(None);
    status.set_wrap(true);
    status.set_xalign(0.0);
    status.set_halign(gtk::Align::Start);
    status.add_css_class("dim-label");
    status.set_visible(false);
    actions.add(&status);
    window.set_default_widget(Some(&save));

    let model_request = Rc::new(Cell::new(0_u64));
    model_events::setup_model_events(&connection, runtime.clone(), model_request.clone());
    action_events::setup_action_events(action_events::ActionEventContext {
        save,
        remove_key,
        correct,
        endpoint: endpoint.clone(),
        api_key: api_key.clone(),
        model_selector: model_selector.clone(),
        model_entry: model_entry.clone(),
        model_row: model_row.clone(),
        status,
        tone_selector,
        shortcut_value,
        runtime: runtime.clone(),
        model_request: model_request.clone(),
    });

    window.present();
    {
        let api_key = api_key.clone();
        let (sender, receiver) = tokio::sync::oneshot::channel();
        runtime.spawn(async move {
            let _ = sender.send(crate::keyring::load_api_key().await);
        });
        glib::MainContext::default().spawn_local(async move {
            if let Ok(Ok(Some(secret))) = receiver.await {
                api_key.set_text(&secret);
            }
        });
    }
    model_fetch::fetch_models(
        endpoint.text().to_string(),
        api_key.text().to_string(),
        runtime,
        model_selector,
        model_entry,
        model_row,
        model_request,
    );
}

fn preferences_window_size() -> (i32, i32) {
    let Some(display) = gtk::gdk::Display::default() else {
        return (560, 520);
    };
    let monitors = display.monitors();
    let Some(monitor) = monitors.item(0).and_downcast::<gtk::gdk::Monitor>() else {
        return (560, 520);
    };
    let geometry = monitor.geometry();
    (
        ((geometry.width() as f64 * 0.8).round() as i32).clamp(420, 640),
        ((geometry.height() as f64 * 0.8).round() as i32).clamp(440, 600),
    )
}

mod action_events;
pub(crate) mod messages;
mod model_events;
mod model_fetch;
mod widgets;

pub(super) fn show_status(status: &gtk::Label, message: &str) {
    status.set_text(&crate::language::translate(message));
    status.set_visible(true);
}
