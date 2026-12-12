//! FakeNitro's emoji and voice soundboard settings (Vencord's FakeNitro): server emoji that need
//! Nitro can be picked in the message box anyway, and go out as a link to
//! the emoji's picture, which Discord shows as an image. Reactions can't be
//! faked like that, so they keep Discord's rules. RustCord does the work
//! (it looks the plugin up by [`FAKE_NITRO_ID`]); the rewriting is here.

use crate::{Plugin, PluginMeta, SettingDef};

pub const FAKE_NITRO_ID: &str = "FakeNitro";

pub struct FakeNitro;

impl Plugin for FakeNitro {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: FAKE_NITRO_ID,
            name: FAKE_NITRO_ID,
            description: "Send emoji as image links and play other servers' sounds through your voice without Nitro. Reactions still need Nitro.",
            authors: &["RustCord"],
            vencord_equivalent: None,
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("soundboard", "Cross-server soundboard", "Play other servers' sounds through your voice while unmuted.", true),
            SettingDef::select("emojiSize", "Emoji size", "How big the picture is that others see.", "48", &[("32", "32 px"), ("48", "48 px"), ("64", "64 px"), ("96", "96 px"), ("128", "128 px")]),
            SettingDef::bool("hyperlink", "Name instead of the link", "Show the emoji's name instead of the whole link in your message.", true),
        ]
    }
}

/// The picture link for an emoji, `size` pixels.
pub fn emoji_url(id: u64, name: &str, animated: bool, size: u32) -> String {
    let ext = if animated { "gif" } else { "webp" };
    let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
    format!("https://cdn.discordapp.com/emojis/{id}.{ext}?size={size}&name={name}&quality=lossless")
}

/// `text` with each `<:name:id>` / `<a:name:id>` that `locked(id, animated)`
/// says you can't send turned into its picture link (as `[name](link)` with
/// `hyperlink`). Code spans and blocks are left alone.
pub fn emoji_links(text: &str, size: u32, hyperlink: bool, locked: impl Fn(u64, bool) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_code = false;
    let mut rest = text;
    while let Some(i) = rest.find(['`', '<']) {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if rest.starts_with('`') {
            in_code = !in_code;
            out.push('`');
            rest = &rest[1..];
            continue;
        }
        match (!in_code).then(|| emoji_token(rest)).flatten() {
            Some((len, animated, name, id)) if locked(id, animated) => {
                let url = emoji_url(id, name, animated, size);
                if hyperlink {
                    out.push_str(&format!("[{name}]({url})"));
                } else {
                    out.push_str(&url);
                }
                rest = &rest[len..];
            }
            _ => {
                out.push('<');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// A `<:name:id>` or `<a:name:id>` at the start of `s`: its length,
/// whether it's animated, the name and the ID.
fn emoji_token(s: &str) -> Option<(usize, bool, &str, u64)> {
    let end = s.find('>').filter(|&e| e < 80)?;
    let inner = &s[1..end];
    let (animated, inner) = match inner.strip_prefix("a:") {
        Some(r) => (true, r),
        None => (false, inner.strip_prefix(':')?),
    };
    let (name, id) = inner.split_once(':')?;
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return None;
    }
    let id = id.parse().ok()?;
    Some((end + 1, animated, name, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_unless_switched_on() {
        assert!(!FakeNitro.meta().default_enabled);
        assert!(crate::Rencord::load(None).enabled(FAKE_NITRO_ID).is_none());
    }

    #[test]
    fn only_locked_emoji_become_links() {
        let locked = |id: u64, _: bool| id == 222;
        let text = "hi <:mine:111> and <a:party:222>!";
        assert_eq!(
            emoji_links(text, 48, true, locked),
            "hi <:mine:111> and [party](https://cdn.discordapp.com/emojis/222.gif?size=48&name=party&quality=lossless)!"
        );
        assert_eq!(
            emoji_links("<:cat:222>", 64, false, locked),
            "https://cdn.discordapp.com/emojis/222.webp?size=64&name=cat&quality=lossless"
        );
    }

    #[test]
    fn code_mentions_and_stray_brackets_are_left_alone() {
        let all = |_: u64, _: bool| true;
        assert_eq!(emoji_links("`<:cat:222>`", 48, true, all), "`<:cat:222>`");
        assert_eq!(emoji_links("<@123> <#456> a < b", 48, true, all), "<@123> <#456> a < b");
        assert_eq!(emoji_links("<:bad name:1>", 48, true, all), "<:bad name:1>");
    }
}
