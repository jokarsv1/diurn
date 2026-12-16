//! 100% Offline Travel & Booking Confirmation Parser (High-Impact #2 — Zero Gmail API cost!).
//! Parses pasted confirmation emails, `.eml` text, flights (IndiGo, Air India, United, Delta, BA, etc.),
//! hotels, trains (IRCTC / Eurostar / Amtrak), and restaurant reservations into structured itinerary cards.

use crate::nlp::{parse_natural_language, ParseOptions};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookingKind {
    Flight,
    Hotel,
    Train,
    Restaurant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedBooking {
    pub kind: BookingKind,
    pub emoji: String,
    pub title: String,
    pub confirmation_code: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub flight_or_train_no: Option<String>,
    pub start_ts: String,
    pub end_ts: String,
    pub start_epoch_ms: i64,
    pub end_epoch_ms: i64,
    pub location: Option<String>,
    pub notes_markdown: String,
}

struct TravelRegexes {
    flight_no: Regex,
    route_iata: Regex,
    pnr: Regex,
    hotel_kw: Regex,
    train_kw: Regex,
    restaurant_kw: Regex,
    party_size: Regex,
}

fn trx() -> &'static TravelRegexes {
    static TRX: OnceLock<TravelRegexes> = OnceLock::new();
    TRX.get_or_init(|| TravelRegexes {
        flight_no: Regex::new(r"\b((?:6E|AI|UK|SG|QP|UA|DL|AA|BA|LH|EK|SQ|QR|AF|KL|CX|NH)\s*-?\s*\d{2,4})\b").unwrap(),
        route_iata: Regex::new(r"\b([A-Z]{3})\s*(?:->|→|to|-|–)\s*([A-Z]{3})\b").unwrap(),
        pnr: Regex::new(r"(?i)\b(?:PNR|Booking\s*(?:Ref|Reference|ID|Code)|Confirmation(?:\s*#|\s*Code)?|Locator)\s*[:#-]?\s*([A-Z0-9]{5,10})\b").unwrap(),
        hotel_kw: Regex::new(r"(?i)\b(?:check-?in|hotel|resort|marriott|hilton|hyatt|taj|oberoi|airbnb|stay\s+at)\b").unwrap(),
        train_kw: Regex::new(r"(?i)\b(?:irctc|vande\s+bharat|rajdhani|shatabdi|amtrak|eurostar|train\s+#?\d{3,5})\b").unwrap(),
        restaurant_kw: Regex::new(r"(?i)\b(?:table\s+for|reservation\s+at|dining|zomato|dineout|opentable|resy)\b").unwrap(),
        party_size: Regex::new(r"(?i)\b(?:table\s+for|party\s+of|guests?)\s*:?\s*(\d{1,2})\b").unwrap(),
    })
}

/// Deterministically parses pasted travel / booking confirmation text completely offline.
/// Returns `None` if the input does not look like a travel or reservation confirmation.
pub fn parse_booking_confirmation(raw_text: &str, opts: &ParseOptions) -> Option<ParsedBooking> {
    let r = trx();
    let trimmed = raw_text.trim();
    if trimmed.len() < 8 {
        return None;
    }

    let flight_no = r.flight_no.captures(trimmed).map(|c| c[1].replace(' ', ""));
    let route = r
        .route_iata
        .captures(trimmed)
        .map(|c| (c[1].to_string(), c[2].to_string()));
    let pnr = r.pnr.captures(trimmed).map(|c| c[1].to_uppercase());

    let is_flight = flight_no.is_some()
        || route.is_some()
        || trimmed.to_lowercase().contains("flight")
        || trimmed.to_lowercase().contains("boarding");
    let is_train = !is_flight && r.train_kw.is_match(trimmed);
    let is_hotel = !is_flight && !is_train && r.hotel_kw.is_match(trimmed);
    let is_restaurant = !is_flight && !is_train && !is_hotel && r.restaurant_kw.is_match(trimmed);

    if !is_flight && !is_train && !is_hotel && !is_restaurant {
        return None;
    }

    // Reuse our proven offline NLP engine for date/time extraction
    let nlp = parse_natural_language(trimmed, opts);

    let (kind, emoji, title, location) = if is_flight {
        let code = flight_no.clone().unwrap_or_else(|| "Flight".into());
        let route_str = route
            .as_ref()
            .map(|(a, b)| format!(" {a} → {b}"))
            .unwrap_or_default();
        let loc = route.as_ref().map(|(a, _)| format!("{a} Airport"));
        (
            BookingKind::Flight,
            "✈️".to_string(),
            format!("Flight {code}{route_str}"),
            loc,
        )
    } else if is_train {
        let loc = nlp
            .location
            .clone()
            .or_else(|| Some("Railway Station".into()));
        (
            BookingKind::Train,
            "🚆".to_string(),
            "Train Journey".to_string(),
            loc,
        )
    } else if is_hotel {
        let loc = nlp.location.clone();
        let title = loc
            .as_ref()
            .map(|l| format!("Hotel Check-in: {l}"))
            .unwrap_or_else(|| "Hotel Check-in".into());
        (BookingKind::Hotel, "🏨".to_string(), title, loc)
    } else {
        let party = r
            .party_size
            .captures(trimmed)
            .map(|c| format!(" (Party of {})", &c[1]))
            .unwrap_or_default();
        let loc = nlp.location.clone();
        let title = loc
            .as_ref()
            .map(|l| format!("Dinner at {l}{party}"))
            .unwrap_or_else(|| format!("Restaurant Reservation{party}"));
        (BookingKind::Restaurant, "🍽️".to_string(), title, loc)
    };

    // Default flight duration 2.5h if no explicit range parsed
    let end_ms = if is_flight && (nlp.end_epoch_ms - nlp.start_epoch_ms) <= 60 * 60 * 1000 {
        nlp.start_epoch_ms + 150 * 60 * 1000
    } else {
        nlp.end_epoch_ms
    };
    let end_ts = jiff::Timestamp::from_millisecond(end_ms)
        .map(|t| t.to_string())
        .unwrap_or_else(|_| nlp.end_ts.clone());

    let mut notes = format!("## {emoji} {title}\n");
    if let Some(ref code) = pnr {
        notes.push_str(&format!("- **Confirmation / PNR:** `{code}`\n"));
    }
    if let Some((ref orig, ref dest)) = route {
        notes.push_str(&format!("- **Route:** {orig} → {dest}\n"));
    }
    if let Some(ref num) = flight_no {
        notes.push_str(&format!("- **Carrier / No:** {num}\n"));
    }
    notes.push_str("\n_Parsed 100% offline by Diurn (zero Gmail API access required)._");

    Some(ParsedBooking {
        kind,
        emoji,
        title,
        confirmation_code: pnr,
        origin: route.as_ref().map(|r| r.0.clone()),
        destination: route.as_ref().map(|r| r.1.clone()),
        flight_or_train_no: flight_no,
        start_ts: nlp.start_ts,
        end_ts,
        start_epoch_ms: nlp.start_epoch_ms,
        end_epoch_ms: end_ms,
        location,
        notes_markdown: notes,
    })
}
