//! Colours: the accent taken from the wallpaper and the palettes built from it.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

pub const fn rgb(hex: u32) -> Color {
    Color { r: ((hex >> 16) & 255) as f32 / 255.0, g: ((hex >> 8) & 255) as f32 / 255.0, b: (hex & 255) as f32 / 255.0, a: 1.0 }
}

impl Color {
    pub const WHITE: Color = rgb(0xffffff);
    pub const BLACK: Color = rgb(0);
    pub const fn alpha(self, a: f32) -> Color {
        Color { a, ..self }
    }
    pub fn mix(self, o: Color, t: f32) -> Color {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Color { r: m(self.r, o.r), g: m(self.g, o.g), b: m(self.b, o.b), a: m(self.a, o.a) }
    }
    pub fn luminance(self) -> f32 {
        let f = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        0.2126 * f(self.r) + 0.7152 * f(self.g) + 0.0722 * f(self.b)
    }
    pub fn contrast(self, o: Color) -> f32 {
        let (a, b) = (self.luminance(), o.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    pub fn hsl(self) -> (f32, f32, f32) {
        let (mx, mn) = (self.r.max(self.g).max(self.b), self.r.min(self.g).min(self.b));
        let (l, d) = ((mx + mn) / 2.0, mx - mn);
        if d < 1e-5 {
            return (0.0, 0.0, l);
        }
        let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-5);
        let h = if mx == self.r {
            ((self.g - self.b) / d).rem_euclid(6.0)
        } else if mx == self.g {
            (self.b - self.r) / d + 2.0
        } else {
            (self.r - self.g) / d + 4.0
        };
        (h * 60.0, s.min(1.0), l)
    }
    pub fn from_hsl(h: f32, s: f32, l: f32) -> Color {
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let hp = h.rem_euclid(360.0) / 60.0;
        let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
        let (r, g, b) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        Color { r: r + m, g: g + m, b: b + m, a: 1.0 }
    }
    pub fn hex(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02x}{:02x}{:02x}", q(self.r), q(self.g), q(self.b))
    }
    /// As style sheets write it: `rgb(47, 124, 246)`.
    pub fn css_rgb(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("rgb({}, {}, {})", q(self.r), q(self.g), q(self.b))
    }
    /// As style sheets write it: `hsl(217, 92%, 57%)`.
    pub fn css_hsl(self) -> String {
        let (h, s, l) = self.hsl();
        // A hue of 359.6 is a red again.
        format!("hsl({}, {}%, {}%)", h.round() as u32 % 360, (s * 100.0).round() as u32, (l * 100.0).round() as u32)
    }
    pub fn parse(s: &str) -> Option<Color> {
        let h = s.trim().trim_start_matches('#');
        (h.len() == 6).then(|| u32::from_str_radix(h, 16).ok()).flatten().map(rgb)
    }
}

/// The hue covering the most of an image, weighted towards colours that read as colours.
/// `None` for a grey image.
pub fn accent(rgba: &[u8]) -> Option<Color> {
    let mut w = [0f32; 36];
    let mut sum = [(0f32, 0f32, 0f32); 36];
    let mut n = 0f32;
    for p in rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 128) {
        let c = Color { r: p[0] as f32 / 255.0, g: p[1] as f32 / 255.0, b: p[2] as f32 / 255.0, a: 1.0 };
        let (h, s, l) = c.hsl();
        n += 1.0;
        let k = s * (1.0 - (2.0 * l - 1.0).abs()).powf(0.7);
        if k < 0.06 {
            continue;
        }
        let i = (h / 10.0) as usize % 36;
        w[i] += k;
        sum[i].0 += c.r * k;
        sum[i].1 += c.g * k;
        sum[i].2 += c.b * k;
    }
    let smooth = |i: usize| w[i] + 0.6 * (w[(i + 1) % 36] + w[(i + 35) % 36]);
    let i = (0..36).max_by(|&a, &b| smooth(a).total_cmp(&smooth(b)))?;
    if w[i] < n * 0.004 || w[i] == 0.0 {
        return None;
    }
    let c = Color { r: sum[i].0 / w[i], g: sum[i].1 / w[i], b: sum[i].2 / w[i], a: 1.0 };
    Some(vivid(c))
}

/// Same hue, in the range where it works as an accent on dark and light glass.
pub fn vivid(c: Color) -> Color {
    let (h, s, l) = c.hsl();
    readable(Color::from_hsl(h, s.clamp(0.55, 0.85), l.clamp(0.58, 0.68)))
}
/// What Monet takes from the wallpaper: six colours standing for the six families of the hue wheel, and the one
/// accent they blend to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monet {
    /// Red, yellow, green, cyan, blue and magenta families, in that order.
    pub palette: [Color; 6],
    /// The six colours mixed into one accent, ready for dark and light glass.
    pub accent: Color,
}

/// Monet: the wallpaper seen as a palette of six hue families, each family's colours averaged, then mixed on the
/// colour wheel into one soft, vivid accent. Where the classic [`accent`] follows only the hue that covers the most
/// of the image, this lets the other families pull it their way: blue with pink becomes a violet-leaning blue,
/// green with autumn orange turns warm — while opposite colours would cancel out in RGB, on the wheel they blend.
/// `None` for a grey image, like [`accent`].
pub fn monet(rgba: &[u8]) -> Option<Monet> {
    // Red (345°–45°)? No: six even families, 0°–60° red to yellow, and so on; a hue sits in the one it starts in.
    let mut w = [0f32; 6];
    let mut sum = [(0f32, 0f32, 0f32); 6];
    let mut n = 0f32;
    for p in rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 128) {
        let c = Color { r: p[0] as f32 / 255.0, g: p[1] as f32 / 255.0, b: p[2] as f32 / 255.0, a: 1.0 };
        let (h, s, l) = c.hsl();
        n += 1.0;
        let k = s * (1.0 - (2.0 * l - 1.0).abs()).powf(0.7);
        if k < 0.06 {
            continue;
        }
        let i = ((h.rem_euclid(360.0)) / 60.0) as usize % 6;
        w[i] += k;
        sum[i].0 += c.r * k;
        sum[i].1 += c.g * k;
        sum[i].2 += c.b * k;
    }
    let total: f32 = w.iter().sum();
    if total < n * 0.004 || total == 0.0 {
        return None;
    }
    // The blended hue is the weighted mean on the colour wheel: `(cos h, sin h)` added up, not hues averaged.
    let (mut x, mut y, mut sat, mut lit) = (0f32, 0f32, 0f32, 0f32);
    for i in 0..6 {
        if w[i] == 0.0 {
            continue;
        }
        let c = Color { r: sum[i].0 / w[i], g: sum[i].1 / w[i], b: sum[i].2 / w[i], a: 1.0 };
        let (h, s, l) = c.hsl();
        let r = h.to_radians();
        x += r.cos() * w[i];
        y += r.sin() * w[i];
        sat += s * w[i];
        lit += l * w[i];
    }
    let hue = y.atan2(x).to_degrees().rem_euclid(360.0);
    // Vivid, legible tones: saturation and lightness stay in a band where the wallpaper's moods survive.
    let sat = (sat / total).clamp(0.55, 0.85);
    let lit = (lit / total).clamp(0.58, 0.68);
    let accent = readable(Color::from_hsl(hue, sat, lit));
    // Six colours for the palette: each family keeps its own place on the wheel and leans towards the blended
    // hue so they belong together; families the wallpaper lacks get a clear tone of that place on the wheel.
    let palette = std::array::from_fn(|i| {
        let center = i as f32 * 60.0 + 30.0;
        let (h, s, l) = if w[i] > 0.0 {
            let c = Color { r: sum[i].0 / w[i], g: sum[i].1 / w[i], b: sum[i].2 / w[i], a: 1.0 };
            let (h, s, l) = c.hsl();
            let lean = ((hue - h + 540.0) % 360.0) - 180.0;
            (h + lean * 0.18, s.clamp(0.55, 0.80), l.clamp(0.58, 0.68))
        } else {
            let lean = ((hue - center + 540.0) % 360.0) - 180.0;
            (center + lean * 0.28, 0.54, 0.64)
        };
        let c = Color::from_hsl(h.rem_euclid(360.0), s, l);
        readable(c.mix(accent, 0.22))
    });
    Some(Monet { palette, accent })
}

/// Same colour, only lighter where it would be lost on dark glass. A grey one stays grey.
pub fn readable(mut out: Color) -> Color {
    // Blues and violets look darker than their lightness says.
    for _ in 0..16 {
        if out.contrast(rgb(0x131318)) >= 5.0 {
            break;
        }
        out = out.mix(Color::WHITE, 0.08);
    }
    out
}

/// The ink that reads best on `bg`: near-black or white, whichever stands out more.
pub fn ink_on(bg: Color) -> Color {
    if bg.contrast(rgb(0x101014)) >= bg.contrast(Color::WHITE) {
        rgb(0x101014)
    } else {
        Color::WHITE
    }
}

/// The colours of a contrast theme of Windows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contrast {
    pub window: Color,
    pub text: Color,
    pub highlight: Color,
    pub highlight_text: Color,
    pub link: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub text: Color,
    pub dim: Color,
    pub faint: Color,
    pub card: Color,
    /// Buttons and the empty part of sliders, rings and switches.
    pub track: Color,
    /// What fields and pickers sit in, and what lies on top there: the chosen item.
    pub well: Color,
    pub raised: Color,
    /// Under the pointer.
    pub glow: Color,
    pub line: Color,
    pub accent: Color,
    /// The ink to put on `accent`.
    pub on_accent: Color,
    /// Six tones for controls by kind: warm, lime, mint, cool, violet and pink. They start as quiet pastels and,
    /// when the Monet accent is chosen, become the wallpaper's six families, each made readable on this theme.
    pub families: [Color; 6],
    /// Whether the tones above came from the wallpaper's Monet palette.
    pub monet: bool,
    /// Glass tint, top and bottom.
    pub tint: (Color, Color),
    /// The opaque fallback when Windows' transparency effects are off.
    pub solid: Color,
    /// The border of the glass, top and bottom.
    pub rim: (Color, Color),
    /// Set in a contrast theme: shapes get this outline, because a faint fill does not show them there.
    pub edge: Option<Color>,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
}

impl Palette {
    pub fn new(dark: bool, accent: Color, strength: f32) -> Self {
        let (h, _, _) = accent.hsl();
        let strength = strength.clamp(0.3, 0.95);
        let on_accent = ink_on(accent);
        if dark {
            let base = Color::from_hsl(h, 0.16, 0.075);
            let deep = Color::from_hsl(h, 0.20, 0.055);
            Self {
                dark,
                text: rgb(0xf6f6f8),
                dim: Color::WHITE.alpha(0.66),
                faint: Color::WHITE.alpha(0.48),
                card: Color::WHITE.alpha(0.065),
                track: Color::WHITE.alpha(0.12),
                well: Color::WHITE.alpha(0.065),
                raised: Color::WHITE.alpha(0.17),
                glow: Color::WHITE.alpha(0.065),
                line: Color::WHITE.alpha(0.09),
                accent,
                on_accent,
                families: [rgb(0xffd27a), rgb(0xd7e484), rgb(0x86e3b9), rgb(0x8cc8ff), rgb(0xc7b3ff), rgb(0xff9dc0)],
                monet: false,
                tint: (base.alpha(strength), deep.alpha((strength + 0.08).min(0.97))),
                solid: Color::from_hsl(h, 0.10, 0.09),
                rim: (Color::WHITE.alpha(0.16), Color::WHITE.alpha(0.048)),
                edge: None,
                good: rgb(0x4ade80),
                warn: rgb(0xfbbf24),
                bad: rgb(0xf87171),
            }
        } else {
            // White glass needs more body than black, or a dark wallpaper makes it look dirty.
            let strength = 1.0 - (1.0 - strength) * 0.62;
            let base = Color::from_hsl(h, 0.30, 0.97);
            let mut accent = accent;
            while accent.contrast(Color::WHITE) < 4.5 {
                accent = accent.mix(Color::BLACK, 0.06);
            }
            Self {
                dark,
                text: rgb(0x16161a),
                dim: Color::BLACK.alpha(0.68),
                faint: Color::BLACK.alpha(0.56),
                card: Color::WHITE.alpha(0.46),
                track: Color::BLACK.alpha(0.08),
                well: Color::BLACK.alpha(0.055),
                raised: Color::WHITE.alpha(0.88),
                glow: Color::BLACK.alpha(0.045),
                line: Color::BLACK.alpha(0.08),
                accent,
                on_accent: Color::WHITE,
                families: [rgb(0xb45309), rgb(0x5c7a16), rgb(0x0b7f57), rgb(0x1a64c9), rgb(0x6737d6), rgb(0xc2185b)],
                monet: false,
                tint: (base.alpha(strength), base.mix(Color::from_hsl(h, 0.35, 0.9), 0.6).alpha((strength + 0.06).min(0.97))),
                solid: Color::from_hsl(h, 0.16, 0.95),
                rim: (Color::WHITE.alpha(0.7), Color::WHITE.alpha(0.21)),
                edge: None,
                good: rgb(0x16a34a),
                warn: rgb(0xb45309),
                bad: rgb(0xdc2626),
            }
        }
    }

    /// A colour made fit to be read on this theme: light enough for dark glass, dark enough on white glass.
    pub fn readable_on(&self, c: Color) -> Color {
        if self.dark {
            return readable(c);
        }
        let mut out = c;
        for _ in 0..32 {
            if out.contrast(Color::WHITE) >= 4.5 {
                break;
            }
            out = out.mix(Color::BLACK, 0.06);
        }
        out
    }

    /// Replaces the six tones by the wallpaper's Monet palette, each made readable on this theme.
    pub fn with_families(mut self, families: [Color; 6]) -> Self {
        self.families = std::array::from_fn(|i| self.readable_on(families[i]));
        self.monet = true;
        self
    }

    /// A tone close to the wallpaper's main hue: for the main surfaces that should feel like one family instead
    /// of six unrelated colours. Without Monet this is simply the semantic family.
    pub fn near(&self, family: usize) -> Color {
        if !self.monet {
            return self.families[family % 6];
        }
        let (h, s, l) = self.accent.hsl();
        let i = family % 6;
        let offsets = [-40.0, -24.0, -8.0, 8.0, 24.0, 40.0];
        let scale = [0.78, 0.86, 0.94, 1.0, 0.92, 0.84];
        self.readable_on(Color::from_hsl((h + offsets[i]).rem_euclid(360.0), (s * scale[i]).clamp(0.32, 0.86), l))
    }

    /// Mixes the glass tint towards a colour taken from the wallpaper (Monet), `amount` from 0 to 1. The glass keeps
    /// its opacity; higher amounts let the wallpaper colour intervene more strongly in the bar and panels.
    pub fn with_wall_tint(mut self, wall: Color, amount: f32) -> Self {
        let amount = if amount.is_finite() { amount.clamp(0.0, 1.0) } else { 0.0 };
        if amount <= 0.0 {
            return self;
        }
        let (h, _, _) = wall.hsl();
        if self.dark {
            let top = Color::from_hsl(h, 0.55, 0.16).alpha(self.tint.0.a);
            let deep = Color::from_hsl(h, 0.62, 0.09).alpha(self.tint.1.a);
            self.tint = (self.tint.0.mix(top, amount), self.tint.1.mix(deep, amount));
            self.solid = self.solid.mix(Color::from_hsl(h, 0.32, 0.10), amount);
        } else {
            let top = Color::from_hsl(h, 0.50, 0.91).alpha(self.tint.0.a);
            let bottom = Color::from_hsl(h, 0.44, 0.85).alpha(self.tint.1.a);
            self.tint = (self.tint.0.mix(top, amount), self.tint.1.mix(bottom, amount));
            self.solid = self.solid.mix(Color::from_hsl(h, 0.34, 0.93), amount);
        }
        self
    }

    /// Only the colours of the theme, and nothing that lets the desktop shine through.
    pub fn contrast(c: Contrast) -> Self {
        // People can put together themes of their own, also ones where the highlight is lost on the background.
        let (accent, on_accent) = if c.highlight.contrast(c.window) >= 3.0 { (c.highlight, c.highlight_text) } else { (c.text, c.window) };
        let warn = if c.link.contrast(c.window) >= 4.5 { c.link } else { c.text };
        Self {
            dark: c.window.luminance() < c.text.luminance(),
            text: c.text,
            dim: c.text,
            faint: c.text,
            card: c.window,
            track: c.window.mix(c.text, 0.25),
            well: c.window,
            raised: c.window,
            glow: accent.alpha(0.3),
            line: c.text,
            accent,
            on_accent,
            families: [c.text; 6],
            monet: false,
            tint: (c.window, c.window),
            solid: c.window,
            rim: (c.text, c.text),
            edge: Some(c.text),
            good: c.text,
            warn,
            bad: warn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn written_for_style_sheets() {
        for (c, in_rgb, in_hsl) in [(0x2f7cf6, "rgb(47, 124, 246)", "hsl(217, 92%, 57%)"), (0xffffff, "rgb(255, 255, 255)", "hsl(0, 0%, 100%)"), (0xff0001, "rgb(255, 0, 1)", "hsl(0, 100%, 50%)")] {
            assert_eq!((rgb(c).css_rgb().as_str(), rgb(c).css_hsl().as_str()), (in_rgb, in_hsl));
        }
    }
    #[test]
    fn hsl_round_trip() {
        for c in [0x336699, 0xffcc00, 0x10ff80, 0x7f7f7f, 0xd76689] {
            let (h, s, l) = rgb(c).hsl();
            assert_eq!(Color::from_hsl(h, s, l).hex(), rgb(c).hex());
        }
    }
    #[test]
    fn a_dull_colour_becomes_readable_and_keeps_its_hue() {
        let c = readable(rgb(0x7b797d));
        assert!(c.contrast(rgb(0x131318)) >= 5.0);
        assert!(c.hsl().1 < 0.1, "grey stays grey");
        assert!(readable(Color::BLACK).contrast(rgb(0x131318)) >= 5.0);
        assert_eq!(readable(Color::WHITE), Color::WHITE);
    }
    #[test]
    fn accent_follows_the_image() {
        let img = |hex: u32, n: usize| [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255].repeat(n);
        let mut px = img(0x808080, 600);
        px.extend(img(0xd05070, 300));
        px.extend(img(0x3060c0, 100));
        let (h, ..) = accent(&px).unwrap().hsl();
        assert!(!(20.0..=330.0).contains(&h), "{h}");
        assert_eq!(accent(&img(0x404040, 100)), None);
        assert_eq!(accent(&[]), None);
    }
    /// WCAG AA for small text, on panels without glass and on what lies on them. On glass the wallpaper has a say too.
    #[test]
    fn small_grey_text_is_readable() {
        for h in (0..360).step_by(15) {
            for dark in [true, false] {
                let p = Palette::new(dark, vivid(Color::from_hsl(h as f32, 0.9, 0.4)), 0.7);
                let on = |c: Color, below: Color| below.mix(c.alpha(1.0), c.a);
                for below in [p.solid, on(p.card, p.solid), on(p.well, p.solid)] {
                    let (dim, faint) = (on(p.dim, below).contrast(below), on(p.faint, below).contrast(below));
                    assert!(faint >= 4.5, "hue {h} dark {dark}: {faint}");
                    assert!(dim >= faint * 1.4, "the two greys can be told apart: {dim} {faint}");
                }
            }
        }
    }
    #[test]
    fn a_contrast_theme_stays_readable() {
        let theme = |[window, text, highlight, highlight_text, link]: [u32; 5]| Contrast {
            window: rgb(window),
            text: rgb(text),
            highlight: rgb(highlight),
            highlight_text: rgb(highlight_text),
            link: rgb(link),
        };
        // The four that come with Windows 11.
        for t in [
            [0x2d3236, 0xffffff, 0xa1bfde, 0x212d3b, 0x70ebde],
            [0x000000, 0xffffff, 0xd6b4fd, 0x2b2b2b, 0x8080ff],
            [0x202020, 0xffffff, 0x8ee3f0, 0x263b50, 0x75e9fc],
            [0xfffaef, 0x3d3d3d, 0x903909, 0xfff5e3, 0x1c5e75],
        ] {
            let p = Palette::contrast(theme(t));
            assert_eq!((p.text, p.solid, p.accent), (rgb(t[1]), rgb(t[0]), rgb(t[2])), "colours of the theme, not ours");
            for ink in [p.text, p.dim, p.faint, p.good, p.warn, p.bad] {
                assert!(ink.contrast(p.solid) >= 4.5, "{t:x?}: {}", ink.contrast(p.solid));
            }
            assert!(p.text.contrast(p.track) >= 4.5 && p.on_accent.contrast(p.accent) >= 4.5, "{t:x?}");
            assert!([p.tint.0, p.tint.1, p.rim.0, p.rim.1, p.card, p.track].iter().all(|c| c.a == 1.0), "nothing shines through");
        }
        // One made by hand, with a highlight and links nobody could see.
        let p = Palette::contrast(theme([0x000000, 0xffffff, 0x101010, 0x202020, 0x000033]));
        assert_eq!((p.accent, p.on_accent, p.warn), (Color::WHITE, Color::BLACK, Color::WHITE));
    }
    #[test]
    fn monet_blends_six_hue_families_and_gives_back_six_colours() {
        let img = |hex: u32, n: usize| [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255].repeat(n);
        // Greys have no colour to take.
        assert_eq!(monet(&img(0x404040, 100)), None);
        assert_eq!(monet(&[]), None);
        // Blue alone: the accent sits in the blue family, and the palette has six opaque colours.
        let blue = monet(&img(0x3060c0, 500)).unwrap();
        assert!((180.0..=260.0).contains(&blue.accent.hsl().0), "{:?}", blue.accent.hsl());
        assert!(blue.accent.contrast(rgb(0x131318)) >= 5.0);
        assert_eq!(blue.palette.len(), 6);
        assert!(blue.palette.iter().all(|c| c.a == 1.0));
        // Pink pulls the blue towards magenta/violet: the mix is no longer just the strongest family.
        let mut mixed = img(0xd05070, 500);
        mixed.extend(img(0x3060c0, 500));
        let both = monet(&mixed).unwrap();
        assert_ne!(both.accent.hex(), blue.accent.hex());
        assert!(both.accent.hsl().0 > blue.accent.hsl().0 || both.accent.hsl().0 < 60.0, "blue {:?}, blue+pink {:?}", blue.accent.hsl(), both.accent.hsl());
        // Same picture, same Monet every time.
        assert_eq!(monet(&mixed), Some(both));
        // On light glass the accent is dark enough to read as well.
        let mut p = Palette::new(false, both.accent, 0.7);
        assert!(p.accent.contrast(Color::WHITE) >= 4.5);
        p = Palette::new(true, both.accent, 0.7);
        assert!(p.accent.contrast(rgb(0x131318)) >= 5.0);
        // The wallpaper tint moves the glass towards that colour and keeps its opacity; 0 changes nothing.
        let plain = Palette::new(true, rgb(0x7aa2f7), 0.62);
        assert_eq!(plain.with_wall_tint(rgb(0xff5500), 0.0), plain);
        let mut tinted = plain.with_wall_tint(rgb(0xff5500), 1.0);
        assert!((tinted.tint.0.hsl().0 - rgb(0xff5500).hsl().0).abs() < 1.0);
        assert_eq!((tinted.tint.0.a, tinted.tint.1.a), (plain.tint.0.a, plain.tint.1.a));
        let light = Palette::new(false, rgb(0x7aa2f7), 0.62);
        tinted = light.with_wall_tint(rgb(0x2266dd), 1.0);
        assert!((tinted.tint.0.hsl().0 - rgb(0x2266dd).hsl().0).abs() < 1.0);
        assert_eq!((tinted.tint.0.a, tinted.tint.1.a), (light.tint.0.a, light.tint.1.a));
        assert!(p.on_accent.contrast(p.accent) > 3.0);
    }
    #[test]
    fn monet_families_colour_controls_and_stay_readable_on_both_themes() {
        let img = |hex: u32, n: usize| [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255].repeat(n);
        let mut px = img(0xd05070, 400);
        px.extend(img(0x3060c0, 300));
        px.extend(img(0x2f8f4e, 300));
        let m = monet(&px).unwrap();
        for dark in [true, false] {
            let plain = Palette::new(dark, m.accent, 0.7);
            // Without Monet the six tones are the familiar semantic pastels (warm, mint, cool, violet, pink).
            assert_eq!(plain.families[0].hex(), if dark { "#ffd27a" } else { "#b45309" });
            assert_eq!(plain.families[3].hex(), if dark { "#8cc8ff" } else { "#1a64c9" });
            let p = Palette::new(dark, m.accent, 0.7).with_families(m.palette);
            assert_eq!(p.families.len(), 6);
            // The tones differ from one kind to the next, and every one reads on the theme it is drawn on.
            assert_ne!(p.families[0].hex(), p.families[3].hex());
            assert_ne!(p.families[2].hex(), p.families[5].hex());
            for col in p.families {
                if dark {
                    assert!(col.contrast(rgb(0x131318)) >= 5.0, "{col:?}");
                } else {
                    assert!(col.contrast(Color::WHITE) >= 4.5, "{col:?}");
                }
            }
            assert!(ink_on(p.families[0]).contrast(p.families[0]) > 4.0);
        }
    }
    #[test]
    fn text_is_readable_on_every_accent() {
        for h in (0..360).step_by(15) {
            for dark in [true, false] {
                let p = Palette::new(dark, vivid(Color::from_hsl(h as f32, 0.9, 0.4)), 0.7);
                assert!(p.text.contrast(p.solid) > 7.0);
                assert!(p.on_accent.contrast(p.accent) > 3.0, "hue {h} dark {dark}: {}", p.on_accent.contrast(p.accent));
            }
        }
    }
}
