//! StreamQualityUnlock: every Go Live resolution and frame rate can be
//! picked, whatever Nitro or server boosts the account has, as before
//! RustCord 0.4.45. Discord may still hold a stream it doesn't allow to a
//! low bitrate, so off unless switched on.

use crate::{Plugin, PluginMeta};

pub const STREAM_QUALITY_UNLOCK_ID: &str = "StreamQualityUnlock";

pub struct StreamQualityUnlock;

impl Plugin for StreamQualityUnlock {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: STREAM_QUALITY_UNLOCK_ID,
            name: STREAM_QUALITY_UNLOCK_ID,
            description: "Lets Go Live use any resolution (up to Source) and 60 FPS without Nitro or server boosts. Discord may still hold such a stream to a low bitrate.",
            authors: &["RustCord"],
            vencord_equivalent: None,
            default_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_unless_switched_on() {
        assert!(!StreamQualityUnlock.meta().default_enabled);
        let r = crate::Rencord::load(None);
        assert!(r.enabled(STREAM_QUALITY_UNLOCK_ID).is_none(), "a fresh config leaves it off");
    }
}
