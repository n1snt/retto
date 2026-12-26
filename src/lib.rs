//! Platform-independent window rules and config commands.
pub mod animation;
pub mod config;
pub mod keys;
pub mod layout;
#[cfg(test)]
mod tests;

use config::Config;
use layout::Tile;
use std::path::Path;
use strum::VariantNames;

pub fn config_command(command: &str, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        "schema" => println!("{}", schema()?),
        "check" => {
            Config::load(path)?;
            println!(
                "valid: {}{}",
                path.display(),
                if path.exists() { "" } else { " (defaults)" }
            );
        }
        "list-bindings" => {
            for (k, v) in Config::load(path)?.keybindings {
                println!("{k} = {v}");
            }
        }
        _ => return Err("expected schema, list-bindings or check".into()),
    }
    Ok(())
}

fn schema() -> Result<String, serde_json::Error> {
    let mut value = serde_json::to_value(schemars::schema_for!(Config))?;
    if let Some(defs) = value["$defs"].as_object_mut() {
        for s in defs.values_mut() {
            if let Some(o) = s.as_object_mut() {
                o.remove("required");
            }
        }
        for name in ["Display", "Layout"] {
            let fields = defs[name]["properties"]
                .as_object()
                .map(|o| o.keys().cloned().collect::<Vec<_>>());
            defs[name]["required"] = serde_json::json!(fields);
        }
    }
    if let Some(o) = value.as_object_mut() {
        o.remove("required");
    }
    value["properties"]["keybindings"]["additionalProperties"] = serde_json::json!({
        "anyOf":[{"enum":Tile::VARIANTS},{"type":"string","pattern":"^layout:[a-zA-Z0-9_-]+$"}]
    });
    serde_json::to_string_pretty(&value)
}
