use ksni::{Tray, TrayMethods, menu::StandardItem};

#[derive(Debug, Default)]
pub struct ClarityTray;

impl Tray for ClarityTray {
    /// Clic gauche sur l'icône : ouvre les Préférences (pas le menu contextuel).
    const MENU_ON_ACTIVATE: bool = false;

    fn id(&self) -> String {
        "clarity".to_owned()
    }

    fn title(&self) -> String {
        "Clarity".to_owned()
    }

    fn icon_name(&self) -> String {
        "clarity-symbolic".to_owned()
    }

    /// Activation suite à un clic sur l'icône : lance les Préférences.
    fn activate(&mut self, _x: i32, _y: i32) {
        open_settings();
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            StandardItem {
                label: crate::language::text("Corriger le presse-papiers", "Correct clipboard")
                    .to_owned(),
                activate: Box::new(|_| super::shortcut::launch_corrector()),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: crate::language::text("Paramètres", "Settings").to_owned(),
                activate: Box::new(|_| open_settings()),
                ..Default::default()
            }
            .into(),
            ksni::MenuItem::Separator,
            StandardItem {
                label: crate::language::text("Quitter Clarity", "Quit Clarity").to_owned(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

fn open_settings() {
    let _ = std::process::Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "io.github.clarity.Clarity",
            "--object-path",
            "/io/github/clarity/Clarity",
            "--method",
            "org.gtk.Actions.Activate",
            "settings",
            "[]",
            "{}",
        ])
        .spawn();
}

pub async fn start() -> Result<ksni::Handle<ClarityTray>, ksni::Error> {
    ClarityTray.spawn().await
}
