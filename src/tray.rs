use ksni::{Tray, TrayMethods, menu::StandardItem};
use std::process::Command;

#[derive(Debug, Default)]
pub struct ClarityTray;

impl Tray for ClarityTray {
    fn id(&self) -> String {
        "clarity".to_owned()
    }

    fn title(&self) -> String {
        "Clarity".to_owned()
    }

    fn icon_name(&self) -> String {
        "clarity-symbolic".to_owned()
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
                activate: Box::new(|_| {
                    if let Ok(executable) = std::env::current_exe() {
                        let _ = Command::new(executable).arg("settings").spawn();
                    }
                }),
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

pub async fn start() -> Result<ksni::Handle<ClarityTray>, ksni::Error> {
    ClarityTray.spawn().await
}
