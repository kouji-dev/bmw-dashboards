//! The colours of each driving mode, from design/design-system/tokens.json.

use crate::state::Mode;

pub type Rgb = [f32; 3]; // 0 to 1, as on the screen

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub bg: Rgb,
    pub panel_2: Rgb,
    pub line: Rgb,
    pub ink: Rgb,
    pub ink_2: Rgb,
    pub ink_3: Rgb,
    pub accent: Rgb,
    pub on_accent: Rgb,
}

pub const DANGER: Rgb = hex(0xffc21a);
pub const ON_DANGER: Rgb = hex(0x1a1000);
pub const ZONE: Rgb = hex(0xe3122d);

const fn hex(c: u32) -> Rgb {
    [(c >> 16) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

const COMFORT: Theme = Theme { bg: hex(0x060a10), panel_2: hex(0x1b2736), line: hex(0x4f6680), ink: hex(0xf4f8fc), ink_2: hex(0xb4c3d3), ink_3: hex(0x8599ae), accent: hex(0x3d9bff), on_accent: hex(0x00101f) };
const SPORT: Theme = Theme { bg: hex(0x0b0605), panel_2: hex(0x331a15), line: hex(0x80503f), ink: hex(0xfff6f3), ink_2: hex(0xdabcb5), ink_3: hex(0xb08a82), accent: hex(0xff4a26), on_accent: hex(0x180300) };
const ECO: Theme = Theme { bg: hex(0x040a08), panel_2: hex(0x172b24), line: hex(0x467060), ink: hex(0xf2fbf7), ink_2: hex(0xb1cdc1), ink_3: hex(0x7fa393), accent: hex(0x2fd6a0), on_accent: hex(0x00140d) };

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

impl Theme {
    pub fn of(mode: Mode) -> Theme {
        [COMFORT, SPORT, ECO][mode as usize]
    }

    /// Part of the way to another theme, for the fade when the mode changes.
    pub fn towards(self, to: Theme, t: f32) -> Theme {
        let m = |a, b| mix(a, b, t);
        Theme { bg: m(self.bg, to.bg), panel_2: m(self.panel_2, to.panel_2), line: m(self.line, to.line), ink: m(self.ink, to.ink), ink_2: m(self.ink_2, to.ink_2), ink_3: m(self.ink_3, to.ink_3), accent: m(self.accent, to.accent), on_accent: m(self.on_accent, to.on_accent) }
    }
}
