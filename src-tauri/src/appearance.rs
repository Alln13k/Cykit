use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CustomTheme {
    pub primary: String,
    pub secondary: String,
    pub tint: String,
    pub glass: u8,
    pub radius: u8,
    pub text_size: String,
}

impl Default for CustomTheme {
    fn default() -> Self {
        Self {
            primary: "#7a5bd6".into(),
            secondary: "#1f8a9c".into(),
            tint: "#8a94a8".into(),
            glass: 50,
            radius: 50,
            text_size: "normal".into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Appearance {
    pub theme: String,
    pub app_theme: String,
    pub custom_theme: CustomTheme,
    pub reduce_transparency: bool,
    pub window_controls: String,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            app_theme: "graphite".into(),
            custom_theme: CustomTheme::default(),
            reduce_transparency: false,
            window_controls: "mac".into(),
        }
    }
}

pub fn valid_color(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
}

impl Appearance {
    pub fn is_valid(&self) -> bool {
        matches!(self.theme.as_str(), "system" | "light" | "dark")
            && matches!(
                self.app_theme.as_str(),
                "graphite"
                    | "horizon"
                    | "ocean"
                    | "foret"
                    | "aurore"
                    | "sable"
                    | "minuit"
                    | "cerise"
                    | "custom"
            )
            && matches!(self.window_controls.as_str(), "mac" | "windows")
            && matches!(
                self.custom_theme.text_size.as_str(),
                "compact" | "normal" | "large"
            )
            && self.custom_theme.glass <= 100
            && self.custom_theme.radius <= 100
            && [
                &self.custom_theme.primary,
                &self.custom_theme.secondary,
                &self.custom_theme.tint,
            ]
            .iter()
            .all(|v| valid_color(v))
    }
}
