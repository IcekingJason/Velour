//! Unit conversion typed straight into search: `10 km to mi`, `100 c to f`, `2 gb in mb`.
//!
//! Bytes use 1024 (what Explorer shows), bits 1000; everything else is the SI or international value.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dim {
    Length,
    Mass,
    Temperature,
    Volume,
    Data,
    Time,
    Speed,
    Area,
    Energy,
}

struct Def {
    dim: Dim,
    /// To the base unit: `(value + offset) * factor`.
    factor: f64,
    offset: f64,
    /// How the unit is written in an answer.
    label: &'static str,
    /// Everything people type for it, lowercase.
    names: &'static [&'static str],
}

const fn u(dim: Dim, factor: f64, label: &'static str, names: &'static [&'static str]) -> Def {
    Def { dim, factor, offset: 0.0, label, names }
}

static UNITS: &[Def] = &[
    // Length, in metres.
    u(Dim::Length, 0.001, "mm", &["mm", "millimeter", "millimeters", "millimetre", "millimetres"]),
    u(Dim::Length, 0.01, "cm", &["cm", "centimeter", "centimeters", "centimetre", "centimetres"]),
    u(Dim::Length, 1.0, "m", &["m", "meter", "meters", "metre", "metres"]),
    u(Dim::Length, 1000.0, "km", &["km", "kilometer", "kilometers", "kilometre", "kilometres"]),
    u(Dim::Length, 0.0254, "in", &["in", "inch", "inches"]),
    u(Dim::Length, 0.3048, "ft", &["ft", "foot", "feet"]),
    u(Dim::Length, 0.9144, "yd", &["yd", "yard", "yards"]),
    u(Dim::Length, 1609.344, "mi", &["mi", "mile", "miles"]),
    u(Dim::Length, 1852.0, "nmi", &["nmi", "nauticalmile", "nauticalmiles"]),
    // Mass, in kilograms.
    u(Dim::Mass, 1e-6, "mg", &["mg", "milligram", "milligrams"]),
    u(Dim::Mass, 1e-3, "g", &["g", "gram", "grams"]),
    u(Dim::Mass, 1.0, "kg", &["kg", "kilogram", "kilograms", "kilo", "kilos"]),
    u(Dim::Mass, 1000.0, "t", &["t", "tonne", "tonnes", "metricton"]),
    u(Dim::Mass, 0.028349523125, "oz", &["oz", "ounce", "ounces"]),
    u(Dim::Mass, 0.45359237, "lb", &["lb", "lbs", "pound", "pounds"]),
    u(Dim::Mass, 6.35029318, "st", &["st", "stone", "stones"]),
    u(Dim::Mass, 907.18474, "ton", &["ton", "tons", "shortton"]),
    // Temperature, in kelvin.
    Def { dim: Dim::Temperature, factor: 1.0, offset: 273.15, label: "C", names: &["c", "celsius", "centigrade"] },
    Def { dim: Dim::Temperature, factor: 5.0 / 9.0, offset: 459.67, label: "F", names: &["f", "fahrenheit"] },
    Def { dim: Dim::Temperature, factor: 1.0, offset: 0.0, label: "K", names: &["k", "kelvin"] },
    // Volume, in litres.
    u(Dim::Volume, 0.001, "ml", &["ml", "milliliter", "milliliters", "millilitre", "millilitres"]),
    u(Dim::Volume, 1.0, "l", &["l", "liter", "liters", "litre", "litres"]),
    u(Dim::Volume, 0.00492892159375, "tsp", &["tsp", "teaspoon", "teaspoons"]),
    u(Dim::Volume, 0.01478676478125, "tbsp", &["tbsp", "tablespoon", "tablespoons"]),
    u(Dim::Volume, 0.0295735295625, "floz", &["floz", "fluidounce", "fluidounces"]),
    u(Dim::Volume, 0.2365882365, "cup", &["cup", "cups"]),
    u(Dim::Volume, 0.473176473, "pt", &["pt", "pint", "pints"]),
    u(Dim::Volume, 0.946352946, "qt", &["qt", "quart", "quarts"]),
    u(Dim::Volume, 3.785411784, "gal", &["gal", "gallon", "gallons"]),
    // Data, in bytes. `kb` means 1024 bytes, as Explorer counts them.
    u(Dim::Data, 0.125, "bit", &["bit", "bits"]),
    u(Dim::Data, 125.0, "kbit", &["kbit", "kbits", "kilobit", "kilobits"]),
    u(Dim::Data, 125000.0, "mbit", &["mbit", "mbits", "megabit", "megabits"]),
    u(Dim::Data, 125000000.0, "gbit", &["gbit", "gbits", "gigabit", "gigabits"]),
    u(Dim::Data, 1.0, "B", &["b", "byte", "bytes"]),
    u(Dim::Data, 1024.0, "KB", &["kb", "kib", "kilobyte", "kilobytes"]),
    u(Dim::Data, 1024.0 * 1024.0, "MB", &["mb", "mib", "megabyte", "megabytes"]),
    u(Dim::Data, 1024.0 * 1024.0 * 1024.0, "GB", &["gb", "gib", "gigabyte", "gigabytes"]),
    u(Dim::Data, 1024.0 * 1024.0 * 1024.0 * 1024.0, "TB", &["tb", "tib", "terabyte", "terabytes"]),
    // Time, in seconds.
    u(Dim::Time, 0.001, "ms", &["ms", "millisecond", "milliseconds"]),
    u(Dim::Time, 1.0, "s", &["s", "sec", "secs", "second", "seconds"]),
    u(Dim::Time, 60.0, "min", &["min", "mins", "minute", "minutes"]),
    u(Dim::Time, 3600.0, "h", &["h", "hr", "hrs", "hour", "hours"]),
    u(Dim::Time, 86400.0, "d", &["d", "day", "days"]),
    u(Dim::Time, 604800.0, "wk", &["wk", "week", "weeks"]),
    // Speed, in metres per second.
    u(Dim::Speed, 1.0, "m/s", &["m/s", "mps", "meterspersecond"]),
    u(Dim::Speed, 1.0 / 3.6, "km/h", &["km/h", "kmh", "kph", "kmph"]),
    u(Dim::Speed, 0.44704, "mph", &["mph"]),
    u(Dim::Speed, 0.5144444444444445, "kn", &["kn", "kt", "knot", "knots"]),
    u(Dim::Speed, 0.3048, "ft/s", &["ft/s", "fps"]),
    // Area, in square metres.
    u(Dim::Area, 0.0001, "cm2", &["cm2", "sqcm"]),
    u(Dim::Area, 1.0, "m2", &["m2", "sqm", "squaremeter", "squaremeters"]),
    u(Dim::Area, 1e6, "km2", &["km2", "sqkm"]),
    u(Dim::Area, 10000.0, "ha", &["ha", "hectare", "hectares"]),
    u(Dim::Area, 4046.8564224, "acre", &["acre", "acres"]),
    u(Dim::Area, 0.09290304, "ft2", &["ft2", "sqft"]),
    u(Dim::Area, 2589988.110336, "mi2", &["mi2", "sqmi"]),
    // Energy, in joules.
    u(Dim::Energy, 1.0, "J", &["j", "joule", "joules"]),
    u(Dim::Energy, 1000.0, "kJ", &["kj", "kilojoule", "kilojoules"]),
    u(Dim::Energy, 4.184, "cal", &["cal", "calorie", "calories"]),
    u(Dim::Energy, 4184.0, "kcal", &["kcal", "kilocalorie", "kilocalories"]),
    u(Dim::Energy, 3600.0, "Wh", &["wh"]),
    u(Dim::Energy, 3.6e6, "kWh", &["kwh"]),
];

/// What to show when only the unit that went in was given.
fn showcase(dim: Dim) -> &'static [&'static str] {
    match dim {
        Dim::Length => &["m", "mi", "ft"],
        Dim::Mass => &["kg", "lb", "oz"],
        Dim::Temperature => &["C", "F", "K"],
        Dim::Volume => &["l", "gal", "cup"],
        Dim::Data => &["MB", "GB", "KB"],
        Dim::Time => &["s", "min", "h"],
        Dim::Speed => &["km/h", "mph", "m/s"],
        Dim::Area => &["m2", "ft2", "km2"],
        Dim::Energy => &["kJ", "kcal", "J"],
    }
}

/// One conversion, ready to show.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// `6.21371 mi`.
    pub text: String,
    /// The target unit as written in answers, e.g. `GB`.
    pub to: &'static str,
    pub value: f64,
    /// What was converted, tidied: `10 km`.
    pub source: String,
}

fn tidy(tok: &str) -> String {
    let s = tok.trim().to_lowercase().replace('²', "2").replace('μ', "u");
    s.strip_prefix('°').unwrap_or(&s).to_string()
}

fn find(tok: &str, dim: Option<Dim>) -> Option<usize> {
    UNITS.iter().position(|u| dim.is_none_or(|d| u.dim == d) && u.names.contains(&tok))
}

fn by_label(label: &str) -> Option<usize> {
    UNITS.iter().position(|u| u.label == label)
}

fn convert(value: f64, from: &Def, to: &Def) -> f64 {
    let base = (value + from.offset) * from.factor;
    base / to.factor - to.offset
}

/// `6.21371 mi` style: six significant digits, no trailing zeros, plain digits.
pub fn fmt(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v == 0.0 {
        return "0".into();
    }
    let digits = v.abs().log10().floor() as i32 + 1;
    let prec = (6 - digits).clamp(0, 12) as usize;
    let s = format!("{v:.prec$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

fn hit(value: f64, from: &Def, from_text: &str, to: usize) -> Hit {
    let t = &UNITS[to];
    let v = convert(value, from, t);
    Hit { text: format!("{} {}", fmt(v), t.label), to: t.label, value: v, source: from_text.to_string() }
}

/// Every conversion `q` asks for: one when it names the unit to convert to, otherwise a few common ones.
/// `comma`: a decimal comma is the decimal point (see `calc::eval`).
pub fn convert_query(q: &str, comma: bool) -> Vec<Hit> {
    let s = q.trim();
    // A number: sign, digits, one decimal point. Without a space before the unit it still reads.
    let bytes = s.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        i += 1;
    }
    let (num_start, mut digits) = (i, 0);
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if digits == 0 {
        return vec![];
    }
    // A decimal point: `.` always, `,` when the language writes decimals that way.
    if i < bytes.len() && (bytes[i] == b'.' || comma && bytes[i] == b',' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)) {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    let num: String = s[num_start..i].replace(',', ".");
    let Ok(value) = num.parse::<f64>() else { return vec![] };
    let rest = s[i..].trim_start();
    let Some((from_tok, after)) = token(rest) else { return vec![] };
    let from_tok = tidy(&from_tok);
    let Some(from_i) = find(&from_tok, None) else { return vec![] };
    let from = &UNITS[from_i];
    let from_text = format!("{} {}", fmt(value), from.label);
    let after = after.trim();
    let after = ["->", "=>", "=", "→"].iter().find_map(|c| after.strip_prefix(c)).unwrap_or(after).trim();
    let after = strip_connector(after);
    if after.is_empty() {
        // Only a unit went in: show what it is worth in the units people compare it with.
        let mut v = vec![];
        for label in showcase(from.dim) {
            if let Some(to) = by_label(label) {
                if UNITS[to].dim == from.dim && to != from_i {
                    v.push(hit(value, from, &from_text, to));
                }
            }
        }
        return v;
    }
    let Some((to_tok, left)) = token(after) else { return vec![] };
    if !left.trim().is_empty() {
        return vec![];
    }
    let to_tok = tidy(&to_tok);
    if to_tok == from_tok || to_tok == from.label.to_lowercase() {
        // Nonsense like `10 km to km` is not worth an answer.
        return vec![];
    }
    match find(&to_tok, Some(from.dim)) {
        Some(to) => vec![hit(value, from, &from_text, to)],
        None => vec![],
    }
}

/// The unit: letters, digits for `m2`, and `°`, `/`, `²` inside it.
fn token(t: &str) -> Option<(String, &str)> {
    let end = t.char_indices().find(|(_, c)| !(c.is_alphanumeric() || matches!(c, '°' | '/' | '²' | '^'))).map_or(t.len(), |(i, _)| i);
    (end > 0).then(|| (t[..end].to_string(), &t[end..]))
}

fn strip_connector(s: &str) -> &str {
    for c in ["to", "in", "as", "into"] {
        if let Some(rest) = s.strip_prefix(c) {
            if rest.starts_with(char::is_whitespace) {
                return rest.trim_start();
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(q: &str) -> String {
        let h = convert_query(q, false);
        assert_eq!(h.len(), 1, "{q}: {h:?}");
        h[0].text.clone()
    }
    #[test]
    fn converts_the_usual_things() {
        assert_eq!(one("10 km to mi"), "6.21371 mi");
        assert_eq!(one("10km in mi"), "6.21371 mi");
        assert_eq!(one("100 c to f"), "212 F");
        assert_eq!(one("32 f to c"), "0 C");
        assert_eq!(one("0 c to k"), "273.15 K");
        assert_eq!(one("1 gb to mb"), "1024 MB");
        assert_eq!(one("1.5 l to ml"), "1500 ml");
        assert_eq!(one("2 h to min"), "120 min");
        assert_eq!(one("1 lb to g"), "453.592 g");
        assert_eq!(one("100 km/h to mph"), "62.1371 mph");
        assert_eq!(one("1 ha to m2"), "10000 m2");
        assert_eq!(one("1 kcal to kj"), "4.184 kJ");
        assert_eq!(one("100 km -> mi"), "62.1371 mi");
    }
    #[test]
    fn a_unit_alone_shows_its_neighbours() {
        let v = convert_query("10 km", false);
        assert_eq!(v.len(), 3, "{v:?}");
        assert_eq!((v[0].text.as_str(), v[1].text.as_str()), ("10000 m", "6.21371 mi"));
        let t = convert_query("100 c", false);
        assert!(t.iter().any(|h| h.to == "F" && h.text == "212 F") && t.iter().all(|h| h.to != "C"));
    }
    #[test]
    fn decimal_comma_and_nonsense() {
        let v = convert_query("1,5 km to m", true);
        assert_eq!(v[0].text, "1500 m");
        assert!(convert_query("10 km to lb", false).is_empty());
        assert!(convert_query("10 km to km", false).is_empty());
        assert!(convert_query("5 apples", false).is_empty());
        assert!(convert_query("hello worlds", false).is_empty());
        assert!(convert_query("10", false).is_empty());
        assert!(convert_query("timer 10", false).is_empty());
        assert!(convert_query("10 km to mi extra", false).is_empty());
    }
    #[test]
    fn formatting() {
        assert_eq!(fmt(212.0), "212");
        assert_eq!(fmt(6.213711922), "6.21371");
        assert_eq!(fmt(0.001234), "0.001234");
        assert_eq!(fmt(0.0), "0");
    }
}
