//! Core: gradual weekly plan builder (stepping stones).
//! Simple transparent growth rules; not therapy, diagnosis or treatment.

#[derive(Debug, Clone, PartialEq)]
pub struct PlanInput {
    pub focus: String,
    pub weeks: u32,
    pub minutes_per_day: u32,
    pub days_per_week: u32,
    pub start_level: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Week {
    pub week: u32,
    pub minutes_per_day: u32,
    pub sessions: u32,
    pub total_minutes: u32,
    pub intensity: u32,
    pub action: String,
    pub rest_days: u32,
    pub checkpoint: bool,
    pub milestone: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub input: PlanInput,
    pub weeks: Vec<Week>,
    pub total_minutes: u32,
    pub total_sessions: u32,
    pub final_minutes: u32,
    pub notes: Vec<String>,
}

pub const FOCUSES: [&str; 5] = ["sleep", "movement", "calm", "social", "routine"];

fn actions(focus: &str) -> [&'static str; 4] {
    match focus {
        "sleep" => ["sleep_wind_down", "sleep_same_time", "sleep_dim", "sleep_morning_light"],
        "movement" => ["movement_walk", "movement_stretch", "movement_stairs", "movement_dance"],
        "social" => ["social_message", "social_call", "social_meet", "social_group"],
        "routine" => ["routine_anchor", "routine_list", "routine_tidy", "routine_review"],
        _ => ["calm_breathing", "calm_grounding", "calm_pause", "calm_nature"],
    }
}

pub fn build_plan(input: PlanInput) -> Result<Plan, String> {
    if !FOCUSES.contains(&input.focus.as_str()) {
        return Err(format!("focus must be one of {}", FOCUSES.join(", ")));
    }
    if !(2..=12).contains(&input.weeks) {
        return Err("weeks must be 2..12".into());
    }
    if !(5..=60).contains(&input.minutes_per_day) {
        return Err("minutesPerDay must be 5..60".into());
    }
    if !(1..=7).contains(&input.days_per_week) {
        return Err("daysPerWeek must be 1..7".into());
    }
    if !(1..=5).contains(&input.start_level) {
        return Err("startLevel must be 1..5".into());
    }
    let cap = (input.minutes_per_day * 2).min(60);
    let mut minutes = if input.start_level <= 2 {
        ((input.minutes_per_day as f64 * 0.6).ceil() as u32).max(5)
    } else {
        input.minutes_per_day
    };
    let acts = actions(&input.focus);
    let mut weeks = Vec::new();
    for w in 1..=input.weeks {
        if w > 1 {
            minutes = ((minutes as f64 * 1.1).round() as u32).min(cap).max(minutes);
            if minutes == weeks.last().map(|x: &Week| x.minutes_per_day).unwrap_or(0) && minutes < cap {
                minutes += 1;
            }
        }
        let milestone = if w == input.weeks {
            "final"
        } else if w == (input.weeks + 1) / 2 {
            "halfway"
        } else {
            "none"
        };
        weeks.push(Week {
            week: w,
            minutes_per_day: minutes,
            sessions: input.days_per_week,
            total_minutes: minutes * input.days_per_week,
            intensity: (input.start_level + (w - 1) / 2).min(5),
            action: acts[((w - 1) % 4) as usize].to_string(),
            rest_days: 7 - input.days_per_week,
            checkpoint: w % 2 == 0 || w == input.weeks,
            milestone: milestone.to_string(),
        });
    }
    let total_minutes = weeks.iter().map(|w| w.total_minutes).sum();
    let total_sessions = weeks.iter().map(|w| w.sessions).sum();
    let final_minutes = weeks.last().map(|w| w.minutes_per_day).unwrap_or(0);
    Ok(Plan {
        input,
        weeks,
        total_minutes,
        total_sessions,
        final_minutes,
        notes: vec!["gentle".into(), "rest".into(), "review".into(), "professional".into()],
    })
}

pub fn demo_input() -> PlanInput {
    PlanInput { focus: "calm".into(), weeks: 6, minutes_per_day: 10, days_per_week: 4, start_level: 2 }
}

pub fn demo_plan() -> Plan {
    build_plan(demo_input()).expect("demo plan is valid")
}

/// Minimal flat-JSON field extraction (no external crates).
fn json_string(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = body.find(&pat)? + pat.len();
    let rest = body[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn json_number(body: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = body.find(&pat)? + pat.len();
    let rest = body[i..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))?;
    rest[..end].parse().ok()
}

pub fn parse_plan_json(body: &str) -> Result<PlanInput, String> {
    let focus = json_string(body, "focus").ok_or("focus (string) is required")?;
    let get = |k: &str| -> Result<u32, String> {
        let v = json_number(body, k).ok_or_else(|| format!("{k} (number) is required"))?;
        if v.fract() != 0.0 || v < 0.0 {
            return Err(format!("{k} must be a non-negative integer"));
        }
        Ok(v as u32)
    };
    Ok(PlanInput {
        focus,
        weeks: get("weeks")?,
        minutes_per_day: get("minutesPerDay")?,
        days_per_week: get("daysPerWeek")?,
        start_level: get("startLevel")?,
    })
}

pub fn plan_json(p: &Plan) -> String {
    let weeks: Vec<String> = p.weeks.iter().map(|w| format!(
        "{{\"week\":{},\"minutesPerDay\":{},\"sessions\":{},\"totalMinutes\":{},\"intensity\":{},\"action\":\"{}\",\"restDays\":{},\"checkpoint\":{},\"milestone\":\"{}\"}}",
        w.week, w.minutes_per_day, w.sessions, w.total_minutes, w.intensity, w.action,
        w.rest_days, w.checkpoint, w.milestone)).collect();
    let notes: Vec<String> = p.notes.iter().map(|n| format!("\"{}\"", n)).collect();
    format!(
        "{{\"input\":{{\"focus\":\"{}\",\"weeks\":{},\"minutesPerDay\":{},\"daysPerWeek\":{},\"startLevel\":{}}},\"weeks\":[{}],\"summary\":{{\"weeks\":{},\"totalMinutes\":{},\"totalSessions\":{},\"finalMinutes\":{}}},\"notes\":[{}]}}",
        p.input.focus, p.input.weeks, p.input.minutes_per_day, p.input.days_per_week,
        p.input.start_level, weeks.join(","), p.weeks.len(), p.total_minutes,
        p.total_sessions, p.final_minutes, notes.join(","))
}

pub fn report(p: &Plan, title: &str) -> String {
    let mut out = format!(
        "ARA 1119 Mental Health Plan — {} (2026-12-17)\nFocus: {} · {} weeks · {} days/week · start level {}\nTotal: {} minutes in {} sessions · final step {} min\n\nStepping stones:\n",
        title, p.input.focus, p.input.weeks, p.input.days_per_week, p.input.start_level,
        p.total_minutes, p.total_sessions, p.final_minutes);
    for w in &p.weeks {
        out += &format!(
            "  week {:>2}  {:>2} min x {}  {:<22} rest {}  intensity {}{}{}\n",
            w.week, w.minutes_per_day, w.sessions, w.action, w.rest_days, w.intensity,
            if w.checkpoint { "  [review]" } else { "" },
            if w.milestone != "none" { format!("  [{}]", w.milestone) } else { String::new() });
    }
    out += "Notes: gentle, rest, review, professional\n";
    out += "A gradual routine builder — not therapy, diagnosis or treatment. In crisis, seek professional help or local emergency services.\n";
    out
}
