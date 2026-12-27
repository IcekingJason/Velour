//! 一言: one quote at a time from uAPI's free endpoint. Enter copies it; the refresh button asks for another.
use super::Plugin;
use crate::ui::g;
use smooth_core::i18n::tr;
use smooth_core::plug::{Item, Panel, Request, Status, Tone};
use smooth_core::uapi;

pub const PLUGIN: Plugin = Plugin {
    id: "saying",
    glyph: g::TEXT,
    triggers: &["一言", "hitokoto", "/一言", "yiyan"],
    name: "A quote",
    placeholder: "Enter for another quote",
    hint: "Enter copies the quote",
    tone: Tone::Warm,
    load,
};

fn load(_request: &Request, key: &str) -> Result<Panel, String> {
    let answer = smooth_platform::uapi::get(&uapi::url("/api/v1/saying", &[]), key, 8_000).map_err(|e| match e {
        smooth_platform::uapi::Failure::Network => tr("Could not connect").to_string(),
        smooth_platform::uapi::Failure::Refused(m) => m,
    })?;
    let quote = uapi::parse_saying(&answer.body).ok_or_else(|| tr("The answer made no sense").to_string())?;
    let sub = [quote.source.trim(), quote.author.trim()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
    Ok(Panel {
        module: PLUGIN.id.into(),
        title: tr("A quote").into(),
        tone: PLUGIN.tone,
        status: Status::Ready,
        chips: vec![],
        items: vec![Item { title: quote.text.clone(), sub, badge: String::new(), open: String::new(), copy: quote.text }],
        note: PLUGIN.hint.into(),
    })
}
