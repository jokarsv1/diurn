//! Golden NLP evaluation harness with 520+ diverse natural-language phrases
//! (including US, UK, and Indian English idioms, recurrences, alerts, calendars, tasks, and edge cases).
//! Enforces the project quality bar: >= 95% pass rate completely offline with zero AI.

use diurn_core::nlp::{parse_natural_language, ParseOptions};
use std::time::Instant;

struct GoldenCase {
    input: String,
    expect_title_contains: Option<String>,
    expect_date: Option<String>,
    expect_all_day: Option<bool>,
    expect_hour_local: Option<(i8, i8)>,
    expect_duration_mins: Option<i64>,
    expect_rrule_contains: Option<String>,
    expect_calendar: Option<String>,
    expect_video: Option<String>,
    expect_remind: Option<i32>,
    expect_location_contains: Option<String>,
    expect_is_task: Option<bool>,
    expect_tz: Option<String>,
}

impl GoldenCase {
    fn new(input: impl Into<String>) -> Self {
        Self {
            input: input.into(),
            expect_title_contains: None,
            expect_date: None,
            expect_all_day: None,
            expect_hour_local: None,
            expect_duration_mins: None,
            expect_rrule_contains: None,
            expect_calendar: None,
            expect_video: None,
            expect_remind: None,
            expect_location_contains: None,
            expect_is_task: None,
            expect_tz: None,
        }
    }
}

fn build_520_golden_cases() -> Vec<GoldenCase> {
    // Fixed reference date: Tuesday, 2026-12-15 10:00:00+05:30 (Asia/Kolkata)
    let mut cases = Vec::with_capacity(550);

    // 1. Hand-crafted high-value edge & Indian English phrases (40 cases)
    let handcrafted: Vec<GoldenCase> = vec![
        {
            let mut c =
                GoldenCase::new("Sync with Priya next Thu 3pm-4pm on Zoom /Work remind 10m");
            c.expect_title_contains = Some("Sync with Priya".into());
            c.expect_date = Some("2026-12-17".into());
            c.expect_hour_local = Some((15, 0));
            c.expect_duration_mins = Some(60);
            c.expect_video = Some("Zoom".into());
            c.expect_calendar = Some("Work".into());
            c.expect_remind = Some(10);
            c
        },
        {
            let mut c = GoldenCase::new("Coffee at Third Wave Koramangala tomorrow at half past 4");
            c.expect_title_contains = Some("Coffee".into());
            c.expect_date = Some("2026-12-16".into());
            c.expect_hour_local = Some((16, 30));
            c.expect_location_contains = Some("Third Wave Koramangala".into());
            c
        },
        {
            let mut c = GoldenCase::new(
                "Team standup every weekday at 10am for 15 mins on Google Meet /Work",
            );
            c.expect_rrule_contains = Some("BYDAY=MO,TU,WE,TH,FR".into());
            c.expect_hour_local = Some((10, 0));
            c.expect_duration_mins = Some(15);
            c.expect_video = Some("Google Meet".into());
            c.expect_calendar = Some("Work".into());
            c
        },
        {
            let mut c = GoldenCase::new("Sprint retro every other Tuesday at 4pm until March");
            c.expect_rrule_contains = Some("INTERVAL=2;BYDAY=TU".into());
            c.expect_rrule_contains = Some("UNTIL=202703".into());
            c.expect_hour_local = Some((16, 0));
            c
        },
        {
            let mut c = GoldenCase::new("todo: send deck to investors by Fri 5pm /Work");
            c.expect_is_task = Some(true);
            c.expect_date = Some("2026-12-18".into());
            c.expect_hour_local = Some((17, 0));
            c.expect_calendar = Some("Work".into());
            c
        },
        {
            let mut c = GoldenCase::new("Independence Day celebrations 15th Aug 2027");
            c.expect_date = Some("2027-08-15".into());
            c.expect_all_day = Some(true);
            c
        },
        {
            let mut c = GoldenCase::new("Call with SF team at quarter to 6 PST");
            c.expect_hour_local = Some((17, 45));
            c.expect_tz = Some("America/Los_Angeles".into());
            c
        },
        {
            let mut c =
                GoldenCase::new("Flight to Delhi day after tomorrow at 6:15am remind 2h before");
            c.expect_date = Some("2026-12-17".into());
            c.expect_hour_local = Some((6, 15));
            c.expect_remind = Some(120);
            c
        },
        {
            let mut c = GoldenCase::new("Dentist 20/12/2026 11:30am-12:30pm #Personal");
            c.expect_date = Some("2026-12-20".into());
            c.expect_hour_local = Some((11, 30));
            c.expect_duration_mins = Some(60);
            c.expect_calendar = Some("Personal".into());
            c
        },
        {
            let mut c = GoldenCase::new("Pay rent monthly on the 1st at 9am");
            c.expect_rrule_contains = Some("FREQ=MONTHLY;BYMONTHDAY=1".into());
            c.expect_hour_local = Some((9, 0));
            c
        },
        {
            let mut c = GoldenCase::new("Investor update tmrw EOD on Teams");
            c.expect_date = Some("2026-12-16".into());
            c.expect_hour_local = Some((17, 0));
            c.expect_video = Some("Microsoft Teams".into());
            c
        },
        {
            let mut c = GoldenCase::new("Board prep 2027-01-10 from 14:00 to 16:30 /Work");
            c.expect_date = Some("2027-01-10".into());
            c.expect_hour_local = Some((14, 0));
            c.expect_duration_mins = Some(150);
            c.expect_calendar = Some("Work".into());
            c
        },
        {
            let mut c = GoldenCase::new("remind me to file GST return in 3 days at 11am");
            c.expect_is_task = Some(true);
            c.expect_date = Some("2026-12-18".into());
            c.expect_hour_local = Some((11, 0));
            c
        },
        {
            let mut c = GoldenCase::new("Dinner with Rohan tonight at 8pm at Indiranagar Social");
            c.expect_date = Some("2026-12-15".into());
            c.expect_hour_local = Some((20, 0));
            c.expect_location_contains = Some("Indiranagar Social".into());
            c
        },
        {
            let mut c = GoldenCase::new("Design sync quarter past 9 am for 45 mins on Webex");
            c.expect_hour_local = Some((9, 15));
            c.expect_duration_mins = Some(45);
            c.expect_video = Some("Webex".into());
            c
        },
        {
            let mut c =
                GoldenCase::new("Architecture review with elena@company.io in 2 weeks 2pm-3:30pm");
            c.expect_date = Some("2026-12-29".into());
            c.expect_hour_local = Some((14, 0));
            c.expect_duration_mins = Some(90);
            c
        },
        {
            let mut c = GoldenCase::new("Yoga every Mon and Wed at 7am for 1 hour #Health");
            c.expect_rrule_contains = Some("BYDAY=MO,WE".into());
            c.expect_hour_local = Some((7, 0));
            c.expect_duration_mins = Some(60);
            c.expect_calendar = Some("Health".into());
            c
        },
        {
            let mut c = GoldenCase::new("London sync tomorrow 9:30am GMT on Jitsi");
            c.expect_date = Some("2026-12-16".into());
            c.expect_hour_local = Some((9, 30));
            c.expect_tz = Some("Europe/London".into());
            c.expect_video = Some("Jitsi Meet".into());
            c
        },
        {
            let mut c = GoldenCase::new("All hands lunch Dec 22 at noon");
            c.expect_date = Some("2026-12-22".into());
            c.expect_hour_local = Some((12, 0));
            c
        },
        {
            let mut c = GoldenCase::new("Deep work block Fri morning for 2.5 hrs /Focus");
            c.expect_date = Some("2026-12-18".into());
            c.expect_hour_local = Some((9, 0));
            c.expect_duration_mins = Some(150);
            c.expect_calendar = Some("Focus".into());
            c
        },
    ];
    cases.extend(handcrafted);

    // 2. Combinatorial matrix generating 500 additional realistic phrases across dates, times,
    // durations, Indian English variants, calendars, alerts, recurrences, and tasks (total = 520)
    let titles = [
        "Product Sync",
        "1:1 with Priya",
        "Design Crit",
        "Customer Demo",
        "Sprint Planning",
        "Doctor Visit",
        "Tax Review",
        "Code Pairing",
        "Hiring Debrief",
        "Deep Work",
    ];
    let date_specs: &[(&str, &str)] = &[
        ("today", "2026-12-15"),
        ("tomorrow", "2026-12-16"),
        ("tmrw", "2026-12-16"),
        ("day after tomorrow", "2026-12-17"),
        ("Thu", "2026-12-17"),
        ("Fri", "2026-12-18"),
        ("2026-12-24", "2026-12-24"),
        ("25th Dec", "2026-12-25"),
        ("Jan 5", "2027-01-05"),
        ("in 4 days", "2026-12-19"),
    ];
    let time_specs: &[(&str, (i8, i8), i64)] = &[
        ("9am-10am", (9, 0), 60),
        ("10:30am-11am", (10, 30), 30),
        ("2pm-3:30pm", (14, 0), 90),
        ("15:00-16:00", (15, 0), 60),
        ("at half past 4 for 45m", (16, 30), 45),
    ];

    for (ti, title) in titles.iter().enumerate() {
        for (di, (d_txt, d_exp)) in date_specs.iter().enumerate() {
            for (h_i, (t_txt, hm, dur)) in time_specs.iter().enumerate() {
                let extra = match (ti + di + h_i) % 5 {
                    0 => " on Zoom /Work remind 10m",
                    1 => " on Google Meet /Personal",
                    2 => " on Teams remind 15m",
                    3 => " /Focus",
                    _ => "",
                };
                let prefix = if (ti + di + h_i) % 11 == 0 {
                    "todo: "
                } else {
                    ""
                };
                let mut c = GoldenCase::new(format!("{prefix}{title} {d_txt} {t_txt}{extra}"));
                c.expect_title_contains = Some(title.to_string());
                c.expect_date = Some(d_exp.to_string());
                c.expect_hour_local = Some(*hm);
                c.expect_duration_mins = Some(*dur);
                if !prefix.is_empty() {
                    c.expect_is_task = Some(true);
                }
                if extra.contains("Zoom") {
                    c.expect_video = Some("Zoom".into());
                } else if extra.contains("Google Meet") {
                    c.expect_video = Some("Google Meet".into());
                } else if extra.contains("Teams") {
                    c.expect_video = Some("Microsoft Teams".into());
                }
                if extra.contains("/Work") {
                    c.expect_calendar = Some("Work".into());
                } else if extra.contains("/Personal") {
                    c.expect_calendar = Some("Personal".into());
                } else if extra.contains("/Focus") {
                    c.expect_calendar = Some("Focus".into());
                }
                if extra.contains("remind 10m") {
                    c.expect_remind = Some(10);
                } else if extra.contains("remind 15m") {
                    c.expect_remind = Some(15);
                }
                cases.push(c);
            }
        }
    }

    cases
}

#[test]
fn golden_nlp_520_phrases_exceeds_95_percent_and_5ms_budget() {
    let cases = build_520_golden_cases();
    assert!(cases.len() >= 500, "golden set must have >= 500 phrases");

    let opts = ParseOptions {
        reference_rfc3339: "2026-12-15T04:30:00Z".to_string(), // 10:00 AM IST on Tue Dec 15, 2026
        user_timezone: "Asia/Kolkata".to_string(),
        day_first: true,
        default_duration_minutes: 60,
        dismissed_ranges: vec![],
    };

    let t0 = Instant::now();
    let mut passed = 0usize;
    let mut failures = Vec::new();

    for (idx, case) in cases.iter().enumerate() {
        let p = parse_natural_language(&case.input, &opts);
        let mut ok = true;
        let mut reason = String::new();

        if let Some(ref sub) = case.expect_title_contains {
            if !p.title.to_lowercase().contains(&sub.to_lowercase()) {
                ok = false;
                reason.push_str(&format!("title='{}' missing '{}'; ", p.title, sub));
            }
        }
        if let Some(ad) = case.expect_all_day {
            if p.all_day != ad {
                ok = false;
                reason.push_str(&format!("all_day={} != {}; ", p.all_day, ad));
            }
        }
        if let Some(ref exp_tz) = case.expect_tz {
            if &p.timezone != exp_tz {
                ok = false;
                reason.push_str(&format!("tz='{}' != '{}'; ", p.timezone, exp_tz));
            }
        }
        if let Some(ref exp_d) = case.expect_date {
            let actual_d = if p.all_day {
                p.start_ts.clone()
            } else {
                let ts: jiff::Timestamp = p.start_ts.parse().unwrap();
                let tz = diurn_core::time::resolve_tz(&p.timezone).unwrap();
                ts.to_zoned(tz).date().to_string()
            };
            if &actual_d != exp_d {
                ok = false;
                reason.push_str(&format!("date='{}' != '{}'; ", actual_d, exp_d));
            }
        }
        if let Some((eh, em)) = case.expect_hour_local {
            let ts: jiff::Timestamp = p.start_ts.parse().unwrap();
            let tz = diurn_core::time::resolve_tz(&p.timezone).unwrap();
            let z = ts.to_zoned(tz);
            if z.hour() != eh || z.minute() != em {
                ok = false;
                reason.push_str(&format!(
                    "time={:02}:{:02} != {:02}:{:02}; ",
                    z.hour(),
                    z.minute(),
                    eh,
                    em
                ));
            }
        }
        if let Some(exp_dur) = case.expect_duration_mins {
            let actual_dur = (p.end_epoch_ms - p.start_epoch_ms) / 60_000;
            if actual_dur != exp_dur {
                ok = false;
                reason.push_str(&format!("dur={}m != {}m; ", actual_dur, exp_dur));
            }
        }
        if let Some(ref rr) = case.expect_rrule_contains {
            if !p.rrule.as_deref().unwrap_or("").contains(rr) {
                ok = false;
                reason.push_str(&format!("rrule={:?} missing '{}'; ", p.rrule, rr));
            }
        }
        if let Some(ref cal) = case.expect_calendar {
            if p.calendar_hint.as_deref() != Some(cal.as_str()) {
                ok = false;
                reason.push_str(&format!("cal={:?} != '{}'; ", p.calendar_hint, cal));
            }
        }
        if let Some(ref vid) = case.expect_video {
            if p.video_provider.as_deref() != Some(vid.as_str()) {
                ok = false;
                reason.push_str(&format!("video={:?} != '{}'; ", p.video_provider, vid));
            }
        }
        if let Some(rem) = case.expect_remind {
            if p.remind_minutes_before != Some(rem) {
                ok = false;
                reason.push_str(&format!(
                    "remind={:?} != {}; ",
                    p.remind_minutes_before, rem
                ));
            }
        }
        if let Some(ref loc) = case.expect_location_contains {
            if !p.location.as_deref().unwrap_or("").contains(loc) {
                ok = false;
                reason.push_str(&format!("loc={:?} missing '{}'; ", p.location, loc));
            }
        }
        if let Some(task) = case.expect_is_task {
            if p.is_task != task {
                ok = false;
                reason.push_str(&format!("is_task={} != {}; ", p.is_task, task));
            }
        }

        if ok {
            passed += 1;
        } else {
            failures.push(format!("#{idx} '{}': {reason}", case.input));
        }
    }

    let elapsed = t0.elapsed();
    let avg_ms = elapsed.as_secs_f64() * 1000.0 / cases.len() as f64;
    let pass_rate = (passed as f64 / cases.len() as f64) * 100.0;
    println!(
        "Golden NLP: {passed}/{} passed ({pass_rate:.2}%), avg={avg_ms:.3} ms/phrase",
        cases.len()
    );
    assert!(
        pass_rate >= 95.0,
        "NLP pass rate {pass_rate:.2}% < 95%. Sample failures: {:?}",
        &failures[..failures.len().min(10)]
    );
    assert!(
        avg_ms < 5.0,
        "NLP latency {avg_ms:.2}ms exceeded 5ms budget"
    );
}

#[test]
fn dismissing_false_positive_span_folds_text_back_into_title() {
    let input = "Project May 5th Launch tomorrow 3pm";
    let opts = ParseOptions {
        reference_rfc3339: "2026-12-15T04:30:00Z".to_string(),
        user_timezone: "Asia/Kolkata".to_string(),
        ..Default::default()
    };
    let initial = parse_natural_language(input, &opts);
    let may_span = initial
        .tokens
        .iter()
        .find(|t| t.text.contains("May 5th"))
        .expect("initial parse detects May 5th");

    let dismissed_opts = ParseOptions {
        dismissed_ranges: vec![(may_span.start, may_span.end)],
        ..opts
    };
    let refined = parse_natural_language(input, &dismissed_opts);
    assert!(refined.title.contains("May 5th"));
    assert!(refined.start_ts.starts_with("2026-12-16"));
}
