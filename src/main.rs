mod api;
mod application;
mod config;
mod keyring;
mod language;
mod shortcut;
mod tone;
mod tray;
mod ui;
use gtk::gio::prelude::*;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("correct") {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("create Tokio runtime");
        let message = match runtime.block_on(application::correct_clipboard()) {
            Ok(()) => {
                language::text("Texte corrigé et copié", "Text corrected and copied").to_owned()
            }
            Err(error) => {
                language::translate(ui::preferences::messages::correction_error_message(&error))
            }
        };
        let _ = notify_rust::Notification::new()
            .summary("Clarity")
            .body(&message)
            .show();
        return;
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("create Tokio runtime");
    let open_preferences = std::env::args().nth(1).as_deref() == Some("settings");
    let app = adw::Application::builder()
        .application_id("io.github.clarity.Clarity")
        .build();
    let handle = runtime.handle().clone();
    let settings_handle = handle.clone();
    app.add_action_entries([gtk::gio::ActionEntry::builder("settings")
        .activate(move |app: &adw::Application, _, _| {
            ui::preferences::show(app, settings_handle.clone());
        })
        .build()]);
    app.connect_activate(move |app| {
        if open_preferences {
            app.activate_action("settings", None);
        }
    });
    let _hold_guard = app.hold();
    let startup_handle = handle.clone();
    app.connect_startup(move |_| {
        startup_handle.spawn(async {
            if let Ok(_tray) = tray::start().await {
                std::future::pending::<()>().await;
            }
        });
        startup_handle.spawn(async {
            let trigger = config::Config::load().unwrap_or_default().shortcut;
            if shortcut::run(trigger.clone()).await.is_err() {
                let fallback = tokio::task::spawn_blocking(move || {
                    shortcut::install_gnome_settings_fallback(&trigger)
                })
                .await;
                let _ = fallback;
                std::future::pending::<()>().await;
            }
        });
    });
    app.run();
}
