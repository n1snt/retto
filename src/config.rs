use crate::{
    animation::Animation,
    keys::Shortcut,
    layout::{Action, Frame, Layout},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

pub const DEFAULTS: &str = include_str!("../config.toml");

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub general: General,
    pub behavior: Behavior,
    pub gaps: Gaps,
    pub cycling: Cycling,
    pub animation: Animation,
    /// An explicit table replaces all shortcuts; use ctrl+alt+a = left-half, for example.
    pub keybindings: BTreeMap<String, String>,
    pub ignore: Ignore,
    #[serde(default)]
    pub layouts: BTreeMap<String, Layout>,
    #[serde(default)]
    pub displays: BTreeMap<String, Display>,
}
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct General {
    /// Register the installed Retto.app as a login item.
    pub launch_at_login: bool,
    /// Show the optional status menu; never show a Dock icon.
    pub menu_bar_icon: bool,
    /// Watch the config file and its parent for edits and atomic saves.
    pub live_reload: bool,
}
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Behavior {
    pub maximize_respects_gaps: bool,
    pub follow_window_to_display: bool,
}
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cycling {
    pub enabled: bool,
    /// Repeated half commands advance through these fractions in (0, 1].
    pub ratios: Vec<f64>,
}
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ignore {
    pub apps: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Display {
    pub gaps: Gaps,
}

#[derive(Debug, Default, Copy, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Gaps {
    /// Points shared by adjacent tiles.
    pub inner: Option<u16>,
    /// Points reserved at the edges of the usable display.
    pub outer: Option<u16>,
    pub top: Option<u16>,
    pub bottom: Option<u16>,
    pub left: Option<u16>,
    pub right: Option<u16>,
    pub horizontal: Option<u16>,
    pub vertical: Option<u16>,
}
impl Gaps {
    pub fn resolved(self, base: Self) -> [f64; 6] {
        let edge = |a: Option<u16>, b| {
            f64::from(a.or(self.outer).or(b).or(base.outer).unwrap_or_default())
        };
        let gap = |a: Option<u16>, b| {
            f64::from(a.or(self.inner).or(b).or(base.inner).unwrap_or_default())
        };
        [
            edge(self.left, base.left),
            edge(self.top, base.top),
            edge(self.right, base.right),
            edge(self.bottom, base.bottom),
            gap(self.horizontal, base.horizontal),
            gap(self.vertical, base.vertical),
        ]
    }
}
fn merge(base: &mut toml::Value, value: toml::Value) {
    if let (Some(dst), toml::Value::Table(src)) = (base.as_table_mut(), &value) {
        for (k, v) in src {
            if k != "keybindings"
                && let Some(old) = dst.get_mut(k)
            {
                merge(old, v.clone());
                continue;
            }
            dst.insert(k.clone(), v.clone());
        }
    } else {
        *base = value;
    }
}
impl Action {
    pub fn parse(name: &str, c: &Config) -> Result<Self, String> {
        if let Some(id) = name.strip_prefix("layout:")
            && let Some(layout) = c.layouts.get(id)
        {
            return Ok(Self::Custom(*layout));
        }
        name.parse()
            .map(Self::Standard)
            .map_err(|_| format!("unknown action {name}; see retto list-actions"))
    }

    pub fn frame(
        &self,
        c: &Config,
        display: &str,
        screen: Frame,
        old: Frame,
        index: usize,
    ) -> Result<Frame, String> {
        let gaps = c.displays.get(display).map(|d| d.gaps).unwrap_or_default();
        let ratio = if c.cycling.enabled {
            c.cycling.ratios[index % c.cycling.ratios.len()]
        } else {
            0.5
        };
        self.place(
            screen,
            old,
            gaps.resolved(c.gaps),
            ratio,
            c.behavior.maximize_respects_gaps,
        )
    }
}
fn ratio(x: f64) -> bool {
    x > 0. && x <= 1.
}
impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let s = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        Self::parse(&s)
    }
    pub fn parse(s: &str) -> Result<Self, String> {
        let mut defaults: toml::Value = toml::from_str(DEFAULTS).map_err(|e| e.to_string())?;
        merge(&mut defaults, toml::from_str(s).map_err(|e| e.to_string())?);
        let c: Self = defaults
            .try_into()
            .map_err(|e: toml::de::Error| e.to_string())?;
        c.validate()?;
        Ok(c)
    }
    fn validate(&self) -> Result<(), String> {
        let r = &self.cycling.ratios;
        if r.is_empty() || !r.iter().copied().all(ratio) {
            return Err("cycling.ratios needs values in (0,1]".into());
        }
        self.animation.validate()?;
        for (name, l) in &self.layouts {
            if name.is_empty()
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
                || !ratio(l.width)
                || !ratio(l.height)
            {
                return Err(format!(
                    "invalid layout {name}: use letters, digits, _ or - and dimensions in (0,1]"
                ));
            }
        }
        if self
            .ignore
            .apps
            .iter()
            .chain(self.displays.keys())
            .any(|s| s.trim().is_empty() || s.contains('\0'))
        {
            return Err("invalid app or display name".into());
        }
        let mut keys = BTreeSet::new();
        for (key, a) in &self.keybindings {
            if !keys.insert(Shortcut::parse(key)?) {
                return Err(format!("duplicate shortcut: {key}"));
            }
            Action::parse(a, self)?;
        }
        Ok(())
    }
}
