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
        if runtime.block_on(application::correct_clipboard()).is_ok() {
            let _ = notify_rust::Notification::new()
                .summary("Clarity")
                .body(language::text(
                    "Texte corrigé et copié",
                    "Text corrected and copied",
                ))
                .show();
        } else {
            let _ = notify_rust::Notification::new()
                .summary("Clarity")
                .body(language::text(
                    "Correction impossible. Vérifiez les paramètres.",
                    "Correction failed. Check your settings.",
                ))
                .show();
        }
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
    if open_preferences {
        let settings_handle = handle.clone();
        app.connect_activate(move |app| {
            ui::preferences::show(app, settings_handle.clone());
        });
        let argv = [std::env::args()
            .next()
            .unwrap_or_else(|| "clarity".to_owned())];
        app.run_with_args(&argv);
        return;
    }

    let _hold_guard = app.hold();
    app.connect_activate(|_| {});
    let startup_handle = handle.clone();
    app.connect_startup(move |_| {
        startup_handle.spawn(async {
            match tray::start().await {
                Ok(_tray) => std::future::pending::<()>().await,
                Err(_) => {
                    let _ = tokio::task::spawn_blocking(|| {
                        notify_rust::Notification::new()
                            .summary("Clarity")
                            .body(language::text(
                                "Icône tray indisponible dans cette session.",
                                "Tray icon unavailable in this session.",
                            ))
                            .show()
                    })
                    .await;
                }
            }
        });
        startup_handle.spawn(async {
            let trigger = config::Config::load().unwrap_or_default().shortcut;
            if shortcut::run(trigger.clone()).await.is_err() {
                let fallback = tokio::task::spawn_blocking(move || {
                    shortcut::install_gnome_settings_fallback(&trigger)
                })
                .await;
                let message = match fallback {
                    Ok(Ok(())) => {
                        language::text("Raccourci global activé.", "Global shortcut enabled.")
                    }
                    _ => language::text(
                        "Raccourci global indisponible : vérifiez les paramètres GNOME.",
                        "Global shortcut unavailable: check GNOME settings.",
                    ),
                };
                let message = message.to_owned();
                let _ = tokio::task::spawn_blocking(move || {
                    notify_rust::Notification::new()
                        .summary("Clarity")
                        .body(&message)
                        .show()
                })
                .await;
                std::future::pending::<()>().await;
            }
        });
    });
    app.run();
}
