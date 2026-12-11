use ashpd::desktop::{
    CreateSessionOptions,
    global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut},
};
use futures_util::StreamExt;
use std::{error::Error, process::Command};

pub async fn run(trigger: String) -> Result<(), Box<dyn Error + Send + Sync>> {
    let portal = GlobalShortcuts::new().await?;
    let session = portal
        .create_session(CreateSessionOptions::default())
        .await?;
    let shortcut = NewShortcut::new("correct-clipboard", "Corriger le texte du presse-papiers")
        .preferred_trigger(trigger.as_str());
    portal
        .bind_shortcuts(&session, &[shortcut], None, BindShortcutsOptions::default())
        .await?
        .response()?;
    let mut activated = portal.receive_activated().await?;
    while let Some(event) = activated.next().await {
        if event.shortcut_id() == "correct-clipboard" {
            launch_corrector();
        }
    }
    Ok(())
}

pub fn launch_corrector() {
    if let Ok(executable) = std::env::current_exe() {
        let _ = Command::new(executable).arg("correct").spawn();
    }
}

/// GNOME Shell 46 does not expose the GlobalShortcuts portal on every Ubuntu
/// installation. Register an equivalent Settings Daemon shortcut as a fallback.
/// Existing custom shortcuts are kept intact and an existing Clarity entry is
/// updated in place.
pub fn install_gnome_settings_fallback(trigger: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
    const ROOT: &str = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings";
    const COLLECTION: &str = "org.gnome.settings-daemon.plugins.media-keys";
    const SCHEMA: &str = "org.gnome.settings-daemon.plugins.media-keys.custom-keybinding";

    let executable = std::env::current_exe()?;
    let command = format!("{} correct", shell_quote(&executable.to_string_lossy()));
    let listing = gsettings(&["get", COLLECTION, "custom-keybindings"])?;
    let paths = parse_string_array(&listing);

    let mut selected = None;
    let mut largest_index = None;
    for path in &paths {
        let name = gsettings(&["get", &format!("{SCHEMA}:{path}"), "name"])
            .ok()
            .and_then(|v| parse_variant_string(&v));
        let existing_command = gsettings(&["get", &format!("{SCHEMA}:{path}"), "command"])
            .ok()
            .and_then(|v| parse_variant_string(&v));
        if name.as_deref() == Some("Clarity")
            || existing_command.as_deref() == Some(command.as_str())
        {
            selected = Some(path.clone());
            break;
        }
        if let Some(index) = path
            .strip_prefix(&format!("{ROOT}/custom"))
            .and_then(|value| value.strip_suffix('/'))
            .and_then(|value| value.parse::<u32>().ok())
        {
            largest_index = Some(largest_index.map_or(index, |largest: u32| largest.max(index)));
        }
    }

    let path =
        selected.unwrap_or_else(|| format!("{ROOT}/custom{}/", largest_index.map_or(0, |i| i + 1)));
    let schema_path = format!("{SCHEMA}:{path}");
    gsettings(&["set", &schema_path, "name", "'Clarity'"])?;
    gsettings(&["set", &schema_path, "command", &variant_string(&command)])?;
    gsettings(&["set", &schema_path, "binding", &format!("'{trigger}'")])?;

    if !paths.contains(&path) {
        let mut updated = paths;
        updated.push(path);
        let serialized = format!(
            "[{}]",
            updated
                .iter()
                .map(|value| variant_string(value))
                .collect::<Vec<_>>()
                .join(", ")
        );
        gsettings(&["set", COLLECTION, "custom-keybindings", &serialized])?;
    }
    Ok(())
}

fn gsettings(args: &[&str]) -> Result<String, Box<dyn Error + Send + Sync>> {
    let output = Command::new("gsettings").args(args).output()?;
    if !output.status.success() {
        return Err(format!(
            "gsettings failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn parse_variant_string(value: &str) -> Option<String> {
    let value = value.trim();
    if value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'') {
        Some(
            value[1..value.len() - 1]
                .replace("\\'", "'")
                .replace("\\\\", "\\"),
        )
    } else {
        None
    }
}

fn parse_string_array(value: &str) -> Vec<String> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .filter_map(parse_variant_string)
        .collect()
}

fn variant_string(value: &str) -> String {
    format!("{:?}", value)
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
