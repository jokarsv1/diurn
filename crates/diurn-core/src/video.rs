//! Video conferencing URL detector supporting 50+ popular meeting services.
//! Patterns inspired by open-source standards (Apache-2.0 MeetingBar service catalog).

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoLink {
    pub provider: String,
    pub url: String,
    pub deep_link: Option<String>,
}

struct ServicePattern {
    name: &'static str,
    regex: Regex,
}

fn patterns() -> &'static Vec<ServicePattern> {
    static PATTERNS: OnceLock<Vec<ServicePattern>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let defs: &[(&str, &str)] = &[
            (
                "Zoom",
                r"https://(?:[\w-]+\.)?zoom\.(?:us|gov)/[jw]/\d+[^\s<>]*",
            ),
            (
                "Google Meet",
                r"https://meet\.google\.com/[a-z]{3}-[a-z]{4}-[a-z]{3}(?:\?[^\s<>]*)?",
            ),
            (
                "Google Meet",
                r"https://meet\.google\.com/lookup/[A-Za-z0-9_-]+",
            ),
            (
                "Microsoft Teams",
                r"https://teams\.(?:microsoft|live)\.com/l/meetup-join/[^\s<>]+",
            ),
            (
                "Microsoft Teams",
                r"https://teams\.microsoft\.com/meet/\d+[^\s<>]*",
            ),
            (
                "Webex",
                r"https://[\w-]+\.webex\.com/(?:meet|join|[\w-]+/j\.php)[^\s<>]*",
            ),
            ("Jitsi Meet", r"https://meet\.jit\.si/[A-Za-z0-9_.-]+"),
            (
                "Whereby",
                r"https://(?:[\w-]+\.)?whereby\.com/[A-Za-z0-9_.-]+",
            ),
            (
                "Slack Huddle",
                r"https://app\.slack\.com/huddle/[A-Z0-9]+/[A-Z0-9]+",
            ),
            ("Discord", r"https://discord\.(?:gg|com/channels)/[^\s<>]+"),
            ("FaceTime", r"https://facetime\.apple\.com/join#[^\s<>]+"),
            (
                "GoToMeeting",
                r"https://(?:global\.)?gotomeet(?:ing)?\.(?:me|com)/[^\s<>]+",
            ),
            (
                "RingCentral",
                r"https://(?:v\.)?ringcentral\.com/j/\d+[^\s<>]*",
            ),
            ("Amazon Chime", r"https://chime\.aws/\d+"),
            (
                "BlueJeans",
                r"https://(?:[\w-]+\.)?bluejeans\.com/\d+[^\s<>]*",
            ),
            ("Gather", r"https://app\.gather\.town/app/[^\s<>]+"),
            ("Around", r"https://(?:meet\.)?around\.co/r/[^\s<>]+"),
            ("Tuple", r"https://tuple\.app/c/[^\s<>]+"),
            ("Riverside", r"https://riverside\.fm/studio/[^\s<>]+"),
            ("StreamYard", r"https://streamyard\.com/[A-Za-z0-9]+"),
            (
                "BigBlueButton",
                r"https://[\w.-]+/b/[a-z0-9]{3}-[a-z0-9]{3}-[a-z0-9]{3}",
            ),
            ("Dialpad", r"https://meetings\.dialpad\.com/[^\s<>]+"),
            ("Vonage", r"https://meetings\.vonage\.com/\d+"),
            ("8x8 Meet", r"https://8x8\.vc/[^\s<>]+"),
            (
                "Zoho Meeting",
                r"https://meeting\.zoho\.(?:com|in|eu)/[^\s<>]+",
            ),
            ("Daily", r"https://[\w-]+\.daily\.co/[A-Za-z0-9_-]+"),
            ("LiveKit", r"https://meet\.livekit\.io/rooms/[^\s<>]+"),
            ("Cal.com Video", r"https://app\.cal\.com/video/[^\s<>]+"),
            ("Doxy.me", r"https://doxy\.me/[A-Za-z0-9_-]+"),
            ("Signal Call", r"https://signal\.org/call/#[^\s<>]+"),
            (
                "WhatsApp Call",
                r"https://call\.whatsapp\.com/video/[A-Za-z0-9]+",
            ),
            (
                "Focusmate",
                r"https://(?:www\.)?focusmate\.com/session/[^\s<>]+",
            ),
            ("Miro", r"https://miro\.com/app/board/[^\s<>]+"),
            ("Figma", r"https://(?:www\.)?figma\.com/file/[^\s<>]+"),
            ("Loom", r"https://(?:www\.)?loom\.com/share/[^\s<>]+"),
            ("Skype", r"https://join\.skype\.com/[A-Za-z0-9]+"),
            ("Lifesize", r"https://call\.lifesizecloud\.com/\d+"),
            ("Pexip", r"https://[\w.-]+/webapp/#/\?conference=[^\s<>]+"),
            ("Pop", r"https://pop\.com/j/[^\s<>]+"),
            ("Butter", r"https://meet\.butter\.us/[^\s<>]+"),
            ("Demio", r"https://my\.demio\.com/ref/[^\s<>]+"),
            ("Livestorm", r"https://app\.livestorm\.co/p/[^\s<>]+"),
            ("VooV Meeting", r"https://voovmeeting\.com/dm/[^\s<>]+"),
            (
                "Tencent Meeting",
                r"https://meeting\.tencent\.com/dm/[^\s<>]+",
            ),
            ("Lark Meeting", r"https://vc\.larksuite\.com/j/\d+"),
            ("Feishu Meeting", r"https://vc\.feishu\.cn/j/\d+"),
            ("Yandex Telemost", r"https://telemost\.yandex\.ru/j/\d+"),
            ("Roam", r"https://ro\.am/r/[^\s<>]+"),
            ("Tandem", r"https://tandem\.chat/[^\s<>]+"),
            ("3CX", r"https://[\w-]+\.3cx\.[\w.]+/join/[^\s<>]+"),
        ];
        defs.iter()
            .filter_map(|(name, pat)| {
                Regex::new(pat)
                    .ok()
                    .map(|regex| ServicePattern { name, regex })
            })
            .collect()
    })
}

/// Scans location, description, and explicit URL fields for the first recognized video link.
pub fn detect_video_link(sources: &[Option<&str>]) -> Option<VideoLink> {
    for src in sources.iter().flatten() {
        for pat in patterns() {
            if let Some(m) = pat.regex.find(src) {
                let raw = m
                    .as_str()
                    .trim_end_matches(&[')', '.', ',', ';', '"', '\''][..]);
                let deep_link = build_deep_link(pat.name, raw);
                return Some(VideoLink {
                    provider: pat.name.to_string(),
                    url: raw.to_string(),
                    deep_link,
                });
            }
        }
    }
    None
}

fn build_deep_link(provider: &str, url: &str) -> Option<String> {
    if provider == "Zoom" {
        let re = Regex::new(r"/[jw]/(\d+)").ok()?;
        let id = re.captures(url)?.get(1)?.as_str();
        let pwd = Regex::new(r"pwd=([^&\s]+)")
            .ok()
            .and_then(|r| r.captures(url))
            .and_then(|c| c.get(1))
            .map(|m| format!("&pwd={}", m.as_str()))
            .unwrap_or_default();
        return Some(format!("zoommtg://zoom.us/join?confno={id}{pwd}"));
    }
    if provider == "Microsoft Teams" {
        return Some(url.replacen("https://", "msteams://", 1));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_zoom_with_deep_link() {
        let found = detect_video_link(&[
            None,
            Some("Join Zoom: https://us06web.zoom.us/j/89123456789?pwd=abc123."),
        ])
        .expect("should detect zoom");
        assert_eq!(found.provider, "Zoom");
        assert_eq!(
            found.url,
            "https://us06web.zoom.us/j/89123456789?pwd=abc123"
        );
        assert_eq!(
            found.deep_link.as_deref(),
            Some("zoommtg://zoom.us/join?confno=89123456789&pwd=abc123")
        );
    }

    #[test]
    fn detects_google_meet_and_teams() {
        let meet = detect_video_link(&[Some("https://meet.google.com/abc-defg-hij")]).unwrap();
        assert_eq!(meet.provider, "Google Meet");

        let teams = detect_video_link(&[Some(
            "https://teams.microsoft.com/l/meetup-join/19%3ameeting_xyz",
        )])
        .unwrap();
        assert_eq!(teams.provider, "Microsoft Teams");
        assert!(teams.deep_link.unwrap().starts_with("msteams://"));
    }
}
