use ksni::{Tray, TrayMethods, menu::StandardItem};
use std::{process::Command, sync::LazyLock};

static CLARITY_ICON: LazyLock<ksni::Icon> = LazyLock::new(|| {
    let image = image::load_from_memory_with_format(
        include_bytes!("../data/icons/hicolor/256x256/apps/clarity.png"),
        image::ImageFormat::Png,
    )
    .expect("Clarity icon must be a valid PNG");
    let width = image.width();
    let height = image.height();
    let mut data = image.into_rgba8().into_vec();
    for pixel in data.as_chunks_mut::<4>().0 {
        pixel.rotate_right(1);
    }
    ksni::Icon {
        width: width as i32,
        height: height as i32,
        data,
    }
});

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
        "clarity".to_owned()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![CLARITY_ICON.clone()]
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Corriger le presse-papiers".to_owned(),
                activate: Box::new(|_| super::shortcut::launch_corrector()),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Paramètres".to_owned(),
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
                label: "Quitter Clarity".to_owned(),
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
