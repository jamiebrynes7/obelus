use gpui_kit::component::ThemeMode;
use gpui_kit::{Hsla, rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u32);

impl Rgb {
    pub fn hsla(self) -> Hsla {
        rgb(self.0).into()
    }
}

impl From<Rgb> for Hsla {
    fn from(colour: Rgb) -> Self {
        colour.hsla()
    }
}

pub struct Palette {
    pub name: &'static str,
    pub light: ColourRoles,
    pub dark: ColourRoles,
}

impl Palette {
    pub fn side(&self, mode: ThemeMode) -> &ColourRoles {
        match mode {
            ThemeMode::Light => &self.light,
            ThemeMode::Dark => &self.dark,
        }
    }
}

pub struct ColourRoles {
    pub background: Rgb,
    pub foreground: Rgb,
    pub sidebar: Rgb,
    pub sidebar_foreground: Rgb,
    pub raised: Rgb,
    pub card: Rgb,
    pub card_foreground: Rgb,
    pub popover: Rgb,
    pub popover_foreground: Rgb,
    pub primary: Rgb,
    pub primary_foreground: Rgb,
    pub muted: Rgb,
    pub muted_foreground: Rgb,
    pub accent: Rgb,
    pub accent_foreground: Rgb,
    pub control: Rgb,
    pub border: Rgb,
    pub input: Rgb,
    pub ring: Rgb,
    pub selection: Rgb,
    pub link: Rgb,
    pub code_background: Rgb,
    pub error: Rgb,
    pub error_foreground: Rgb,
    pub success: Rgb,
    pub success_foreground: Rgb,
    pub warning: Rgb,
    pub warning_foreground: Rgb,
    pub info: Rgb,
    pub info_foreground: Rgb,
    pub magenta: Rgb,
    pub blue: Rgb,
    pub status_buttons: StatusButtons,
    pub syntax: SyntaxRoles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusButtons {
    Tinted,
    Solid,
}

pub struct SyntaxRoles {
    pub keyword: Rgb,
    pub function: Rgb,
    pub type_name: Rgb,
    pub string: Rgb,
    pub string_escape: Rgb,
    pub constant: Rgb,
    pub attribute: Rgb,
    pub property: Rgb,
    pub comment: Rgb,
    pub doc_comment: Rgb,
    pub operator: Rgb,
    pub punctuation: Rgb,
}
