use std::env;

use ratatui::{
    style::{Color, Modifier, Style},
    symbols::border,
};

use crate::cli::ThemeChoice;

#[cfg(test)]
#[path = "theme_tests.rs"]
mod tests;

#[derive(Clone, Copy)]
pub enum Depth {
    TrueColor,
    Indexed,
    Ansi,
}

impl Depth {
    fn detect(term: &str) -> Self {
        let color_term = env::var("COLORTERM").unwrap_or_default();
        if matches!(color_term.as_str(), "truecolor" | "24bit")
            || term.ends_with("-direct")
            || term == "xterm-ghostty"
        {
            Self::TrueColor
        } else if term.contains("256color") {
            Self::Indexed
        } else {
            Self::Ansi
        }
    }
}

struct Token(u32, u8, Color);

impl Token {
    fn at(&self, depth: Depth) -> Color {
        match depth {
            Depth::TrueColor => Color::Rgb((self.0 >> 16) as u8, (self.0 >> 8) as u8, self.0 as u8),
            Depth::Indexed => Color::Indexed(self.1),
            Depth::Ansi => self.2,
        }
    }
}

// Catppuccin Mocha tokens used by Flux, with xterm and ANSI equivalents.
const MAUVE: Token = Token(0xcba6f7, 183, Color::LightMagenta);
const RED: Token = Token(0xf38ba8, 211, Color::LightRed);
const PINK: Token = Token(0xf5c2e7, 218, Color::Magenta);
const PEACH: Token = Token(0xfab387, 216, Color::LightYellow);
const YELLOW: Token = Token(0xf9e2af, 223, Color::Yellow);
const GREEN: Token = Token(0xa6e3a1, 151, Color::LightGreen);
const BLUE: Token = Token(0x89b4fa, 111, Color::LightBlue);
const LAVENDER: Token = Token(0xb4befe, 147, Color::LightCyan);
const TEXT: Token = Token(0xcdd6f4, 189, Color::White);
const SUBTEXT_0: Token = Token(0xa6adc8, 146, Color::Gray);
const SURFACE_1: Token = Token(0x45475a, 239, Color::DarkGray);
const SURFACE_0: Token = Token(0x313244, 236, Color::DarkGray);
const BASE: Token = Token(0x1e1e2e, 234, Color::Black);
const MANTLE: Token = Token(0x181825, 233, Color::Black);
const CRUST: Token = Token(0x11111b, 233, Color::Black);

pub struct Glyphs {
    pub ascii: bool,
    pub border: border::Set<'static>,
    pub fill: char,
    pub empty: char,
    pub levels: [char; 8],
    pub ascending: char,
    pub descending: char,
    pub selection: char,
}

impl Glyphs {
    fn new(ascii: bool) -> Self {
        if ascii {
            Self {
                ascii,
                border: border::Set {
                    top_left: "+",
                    top_right: "+",
                    bottom_left: "+",
                    bottom_right: "+",
                    vertical_left: "|",
                    vertical_right: "|",
                    horizontal_top: "-",
                    horizontal_bottom: "-",
                },
                fill: '#',
                empty: '.',
                levels: ['.', ':', '-', '=', '+', '*', '%', '#'],
                ascending: '^',
                descending: 'v',
                selection: '>',
            }
        } else {
            Self {
                ascii,
                border: border::PLAIN,
                fill: '■',
                empty: '·',
                levels: ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'],
                ascending: '▲',
                descending: '▼',
                selection: '▌',
            }
        }
    }
}

pub struct Theme {
    pub base: Color,
    pub panel: Color,
    pub overlay: Color,
    pub text: Color,
    pub muted: Color,
    pub border: Color,
    pub active: Color,
    pub brand: Color,
    pub cpu: Color,
    pub memory: Color,
    pub swap: Color,
    pub storage: Color,
    pub download: Color,
    pub upload: Color,
    pub selection_bg: Color,
    pub healthy: Color,
    pub warning: Color,
    pub critical: Color,
    pub empty: Color,
    pub glyphs: Glyphs,
    mono: bool,
}

impl Theme {
    pub fn detect(choice: ThemeChoice, ascii: bool) -> Self {
        let term = env::var("TERM").unwrap_or_default();
        let locale = ["LC_ALL", "LC_CTYPE", "LANG"]
            .iter()
            .filter_map(|key| env::var(key).ok())
            .find(|value| !value.is_empty());
        let ascii = ascii
            || matches!(term.as_str(), "vt100" | "dumb")
            || locale
                .is_some_and(|value| !value.to_ascii_lowercase().replace('-', "").contains("utf8"));
        let choice = if env::var_os("NO_COLOR").is_some() {
            ThemeChoice::Mono
        } else {
            choice
        };
        Self::new(choice, Depth::detect(&term), ascii)
    }

    pub fn new(choice: ThemeChoice, depth: Depth, ascii: bool) -> Self {
        let mono = choice == ThemeChoice::Mono;
        let color = |token: Token| if mono { Color::Reset } else { token.at(depth) };
        Self {
            base: color(BASE),
            panel: color(MANTLE),
            overlay: color(CRUST),
            text: color(TEXT),
            muted: color(SUBTEXT_0),
            border: color(SURFACE_1),
            active: color(MAUVE),
            brand: color(MAUVE),
            cpu: color(MAUVE),
            memory: color(BLUE),
            swap: color(LAVENDER),
            storage: color(PEACH),
            download: color(GREEN),
            upload: color(PINK),
            selection_bg: color(SURFACE_1),
            healthy: color(GREEN),
            warning: color(YELLOW),
            critical: color(RED),
            empty: color(SURFACE_0),
            glyphs: Glyphs::new(ascii),
            mono,
        }
    }

    pub fn selection(&self) -> Style {
        if self.mono {
            Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else {
            Style::new()
                .bg(self.selection_bg)
                .fg(self.text)
                .add_modifier(Modifier::BOLD)
        }
    }

    pub fn empty(&self) -> Style {
        if self.mono {
            Style::new().add_modifier(Modifier::DIM)
        } else {
            Style::new().fg(self.empty)
        }
    }
}
