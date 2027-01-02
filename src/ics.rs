//! Reads a calendar in the iCalendar format, which every calendar service can
//! export, and works out what comes next: repeats, exceptions and time zones.

use crate::study;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const DAY: i64 = 86_400;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Event {
    /// When it starts and ends, in seconds since 1970.
    pub start: i64,
    pub end: i64,
    /// The same on the clock on your wall.
    pub at: i64,
    pub until: i64,
    pub whole_day: bool,
    pub title: String,
    pub place: String,
    /// The link of a video call.
    pub call: String,
    pub uid: String,
    /// The calendars it is in.
    pub from: Vec<u64>,
}

/// Turns a time into the one on the clock here.
pub type Local<'a> = &'a dyn Fn(i64) -> i64;

pub fn days(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (i64::from(m) + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(d) - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// The date of a day, counted from 1970.
pub fn date(day: i64) -> (i64, u32, u32) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, (doy - (153 * mp + 2) / 5 + 1) as u32)
}

fn month_days(y: i64, m: u32) -> i64 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    days(ny, nm, 1) - days(y, m, 1)
}

/// 0 is Monday.
pub fn weekday(day: i64) -> i64 {
    (day + 3).rem_euclid(7)
}

// ---------------------------------------------------------------- lines

struct Line {
    name: String,
    params: String,
    value: String,
}

impl Line {
    fn param(&self, name: &str) -> Option<&str> {
        self.params.split(';').find_map(|p| p.split_once('=').filter(|(k, _)| k.eq_ignore_ascii_case(name))).map(|(_, v)| v.trim_matches('"'))
    }
}

fn lines(text: &str) -> Vec<Line> {
    let mut whole: Vec<String> = vec![];
    for l in text.lines() {
        match (l.strip_prefix([' ', '\t']), whole.last_mut()) {
            // A long line goes on here.
            (Some(rest), Some(last)) => last.push_str(rest),
            _ => whole.push(l.to_string()),
        }
    }
    let split = |l: &String| {
        // The first ":" that is not inside quotes.
        let mut quoted = false;
        let at = l.char_indices().find(|(_, c)| {
            quoted ^= *c == '"';
            *c == ':' && !quoted
        })?;
        let (head, value) = (&l[..at.0], &l[at.0 + 1..]);
        let (name, params) = head.split_once(';').unwrap_or((head, ""));
        Some(Line { name: name.to_uppercase(), params: params.into(), value: value.trim_end().into() })
    };
    whole.iter().filter_map(split).collect()
}

fn plain(s: &str) -> String {
    let (mut out, mut chars) = (String::new(), s.chars());
    while let Some(c) = chars.next() {
        match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('n' | 'N') => out.push(' '),
                Some(c) => out.push(c),
                None => {}
            },
            _ => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect()
}

// ---------------------------------------------------------------- times

#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    Day(i64),
    /// Seconds since 1970 in the time zone that goes with it.
    Wall(i64),
    Utc(i64),
}

fn when(s: &str) -> Option<When> {
    let s = s.trim();
    let num = |r: std::ops::Range<usize>| s.get(r)?.parse::<u32>().ok();
    let (y, m, d) = (num(0..4)?, num(4..6)?, num(6..8)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let day = days(y.into(), m, d);
    if s.len() < 15 {
        return Some(When::Day(day));
    }
    let t = day * DAY + i64::from(num(9..11)?) * 3600 + i64::from(num(11..13)?) * 60 + i64::from(num(13..15)?);
    Some(if s.ends_with('Z') { When::Utc(t) } else { When::Wall(t) })
}

fn offset(s: &str) -> Option<i64> {
    let (sign, n) = (if s.starts_with('-') { -1 } else { 1 }, s.trim_start_matches(['+', '-']));
    let part = |r: std::ops::Range<usize>| n.get(r).and_then(|v| v.parse::<i64>().ok());
    Some(sign * (part(0..2)? * 3600 + part(2..4)? * 60 + part(4..6).unwrap_or(0)))
}

fn length(s: &str) -> i64 {
    let (mut total, mut n) = (0, 0);
    for c in s.chars() {
        match c {
            '0'..='9' => n = n * 10 + i64::from(c as u8 - b'0'),
            'W' | 'D' | 'H' | 'M' | 'S' => {
                total += n * match c { 'W' => 7 * DAY, 'D' => DAY, 'H' => 3600, 'M' => 60, _ => 1 };
                n = 0;
            }
            _ => {}
        }
    }
    if s.starts_with('-') { -total } else { total }
}

/// One change of the clocks, such as the start of summer time.
#[derive(Clone, Debug, Default)]
struct Shift {
    start: i64,
    to: i64,
    from: i64,
    rule: Option<Rule>,
}

#[derive(Default)]
struct Zone(Vec<Shift>);

impl Zone {
    /// How far this zone is ahead of UTC at a time on its clocks.
    fn ahead(&self, wall: i64) -> i64 {
        let last = self.0.iter().filter_map(|s| {
            let at = match &s.rule {
                None => s.start,
                Some(r) => {
                    let (y, ..) = date(wall.div_euclid(DAY));
                    let time = s.start.rem_euclid(DAY);
                    [y, y - 1].into_iter().flat_map(|y| r.in_year(y, s.start.div_euclid(DAY))).map(|d| d * DAY + time).filter(|t| *t <= wall && *t >= s.start && r.until.is_none_or(|u| *t <= u + DAY)).max()?
                }
            };
            (at <= wall).then_some((at, s.to))
        });
        last.max_by_key(|s| s.0).map(|s| s.1).or_else(|| self.0.iter().min_by_key(|s| s.start).map(|s| s.from)).unwrap_or(0)
    }
}

// ---------------------------------------------------------------- repeats

#[derive(Clone, Debug, Default)]
struct Rule {
    every: char, // D, W, M or Y
    step: i64,
    count: Option<usize>,
    until: Option<i64>,
    /// Which one in the month, 0 for all, and the day of the week.
    weekdays: Vec<(i64, i64)>,
    month_days: Vec<i64>,
    months: Vec<u32>,
    places: Vec<i64>,
    week_start: i64,
}

impl Rule {
    fn read(s: &str) -> Option<Rule> {
        const NAMES: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
        let mut r = Rule { step: 1, ..Default::default() };
        for (k, v) in s.split(';').filter_map(|p| p.split_once('=')) {
            let numbers = || v.split(',').filter_map(|n| n.trim().parse::<i64>().ok()).collect::<Vec<_>>();
            match k {
                "FREQ" => r.every = match v { "DAILY" => 'D', "WEEKLY" => 'W', "MONTHLY" => 'M', "YEARLY" => 'Y', _ => return None },
                "INTERVAL" => r.step = v.parse().ok().filter(|n| *n > 0)?,
                "COUNT" => r.count = v.parse().ok(),
                "UNTIL" => r.until = when(v).map(|w| match w { When::Day(d) => d * DAY + DAY - 1, When::Wall(t) | When::Utc(t) => t }),
                "BYDAY" => {
                    r.weekdays = v.split(',').filter_map(|d| {
                        let (n, name) = d.trim().split_at_checked(d.trim().len().checked_sub(2)?)?;
                        Some((n.trim_start_matches('+').parse().unwrap_or(0), NAMES.iter().position(|x| *x == name)? as i64))
                    }).collect();
                }
                "BYMONTHDAY" => r.month_days = numbers(),
                "BYMONTH" => r.months = numbers().into_iter().map(|n| n as u32).collect(),
                "BYSETPOS" => r.places = numbers(),
                "WKST" => r.week_start = NAMES.iter().position(|x| *x == v).unwrap_or(0) as i64,
                _ => {}
            }
        }
        (r.every != '\0').then_some(r)
    }

    fn in_month(&self, y: i64, m: u32, first: i64) -> Vec<i64> {
        let (one, n) = (days(y, m, 1), month_days(y, m));
        let mut out: Vec<i64> = vec![];
        if !self.month_days.is_empty() {
            out = self.month_days.iter().map(|d| if *d < 0 { n + d } else { d - 1 }).filter(|d| (0..n).contains(d)).map(|d| one + d).collect();
            if !self.weekdays.is_empty() {
                out.retain(|d| self.weekdays.iter().any(|w| w.1 == weekday(*d)));
            }
        } else if !self.weekdays.is_empty() {
            for (nth, w) in &self.weekdays {
                let all: Vec<i64> = (one..one + n).filter(|d| weekday(*d) == *w).collect();
                match nth {
                    0 => out.extend(all),
                    k if *k > 0 => out.extend(all.get(*k as usize - 1)),
                    k => out.extend(all.len().checked_sub(k.unsigned_abs() as usize).and_then(|i| all.get(i))),
                }
            }
        } else {
            let d = i64::from(date(first).2);
            if d <= n {
                out.push(one + d - 1);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    fn in_year(&self, y: i64, first: i64) -> Vec<i64> {
        let months = if self.months.is_empty() { vec![date(first).1] } else { self.months.clone() };
        let mut out: Vec<i64> = months.into_iter().filter(|m| (1..=12).contains(m)).flat_map(|m| self.in_month(y, m, first)).collect();
        out.sort_unstable();
        out
    }

    /// The days on which it happens, from the first one up to `last`.
    fn all(&self, first: i64, from: i64, last: i64) -> Vec<i64> {
        let (y0, m0, _) = date(first);
        let week = first - (weekday(first) - self.week_start).rem_euclid(7);
        let mut out: Vec<i64> = vec![];
        let mut seen = 0;
        // With a count, all of them have to be counted. Without one, skip ahead.
        let skip = if self.count.is_some() { 0 } else {
            let far = (from - first).max(0) / match self.every { 'D' => 1, 'W' => 7, 'M' => 31, _ => 366 };
            (far / self.step - 2).max(0)
        };
        for i in skip..skip + 20_000 {
            let n = i * self.step;
            let (begins, mut set) = match self.every {
                'D' => {
                    let d = first + n;
                    let (_, m, md) = date(d);
                    let ok = (self.months.is_empty() || self.months.contains(&m))
                        && (self.weekdays.is_empty() || self.weekdays.iter().any(|w| w.1 == weekday(d)))
                        && (self.month_days.is_empty() || self.month_days.contains(&i64::from(md)));
                    (d, if ok { vec![d] } else { vec![] })
                }
                'W' => {
                    let w = week + n * 7;
                    let wanted = |d: &i64| if self.weekdays.is_empty() { weekday(*d) == weekday(first) } else { self.weekdays.iter().any(|x| x.1 == weekday(*d)) };
                    (w, (w..w + 7).filter(wanted).filter(|d| self.months.is_empty() || self.months.contains(&date(*d).1)).collect())
                }
                'M' => {
                    let k = i64::from(m0) - 1 + n;
                    let (y, m) = (y0 + k.div_euclid(12), k.rem_euclid(12) as u32 + 1);
                    (days(y, m, 1), if self.months.is_empty() || self.months.contains(&m) { self.in_month(y, m, first) } else { vec![] })
                }
                _ => (days(y0 + n, 1, 1), self.in_year(y0 + n, first)),
            };
            if begins > last {
                break;
            }
            if !self.places.is_empty() {
                let len = set.len() as i64;
                set = self.places.iter().filter_map(|p| set.get(usize::try_from(if *p < 0 { len + p } else { p - 1 }).ok()?).copied()).collect();
                set.sort_unstable();
            }
            for d in set.into_iter().filter(|d| *d >= first) {
                seen += 1;
                if self.count.is_some_and(|c| seen > c) {
                    return out;
                }
                if d >= from && d <= last {
                    out.push(d);
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------- the calendar

#[derive(Default)]
struct Raw {
    uid: String,
    title: String,
    place: String,
    call: String,
    zone: String,
    start: Option<When>,
    end: Option<When>,
    end_zone: String,
    length: Option<i64>,
    rule: Option<Rule>,
    not: Vec<(When, String)>,
    also: Vec<(When, String)>,
    instead_of: Option<(When, String)>,
    off: bool,
}

/// The name of the calendar, and what happens between `from` and `to`. `owner` is
/// the address of its account, so that what you declined can be left out.
pub fn read(text: &str, owner: &str, from: i64, to: i64, local: Local) -> Option<(String, Vec<Event>)> {
    if !text.trim_start_matches('\u{feff}').trim_start().starts_with("BEGIN:VCALENDAR") {
        return None;
    }
    let (mut name, mut zones, mut raws) = (String::new(), BTreeMap::<String, Zone>::new(), Vec::<Raw>::new());
    let (mut zone, mut shift, mut raw): (Option<(String, Zone)>, Option<Shift>, Option<Raw>) = (None, None, None);
    let mut deeper = 0; // inside an alarm
    for l in lines(text) {
        let v = l.value.as_str();
        match (l.name.as_str(), v) {
            ("BEGIN", "VTIMEZONE") => zone = Some(Default::default()),
            ("BEGIN", "STANDARD" | "DAYLIGHT") => shift = Some(Shift::default()),
            ("BEGIN", "VEVENT") => raw = Some(Raw::default()),
            ("BEGIN", _) if raw.is_some() => deeper += 1,
            ("END", "STANDARD" | "DAYLIGHT") => {
                if let (Some(z), Some(s)) = (&mut zone, shift.take()) {
                    z.1 .0.push(s);
                }
            }
            ("END", "VTIMEZONE") => {
                if let Some((id, z)) = zone.take() {
                    zones.insert(id, z);
                }
            }
            ("END", "VEVENT") => {
                raws.extend(raw.take());
                deeper = 0;
            }
            ("END", _) if deeper > 0 => deeper -= 1,
            ("X-WR-CALNAME", _) => name = plain(v),
            _ => {
                if let Some(s) = &mut shift {
                    match l.name.as_str() {
                        "DTSTART" => s.start = match when(v) { Some(When::Wall(t) | When::Utc(t)) => t, Some(When::Day(d)) => d * DAY, None => 0 },
                        "TZOFFSETTO" => s.to = offset(v).unwrap_or(0),
                        "TZOFFSETFROM" => s.from = offset(v).unwrap_or(0),
                        "RRULE" => s.rule = Rule::read(v),
                        _ => {}
                    }
                } else if let Some(z) = &mut zone {
                    if l.name == "TZID" {
                        z.0 = v.to_string();
                    }
                } else if let Some(r) = raw.as_mut().filter(|_| deeper == 0) {
                    let zone = || l.param("TZID").unwrap_or("").to_string();
                    let many = || v.split(',').filter_map(when).map(|w| (w, zone())).collect::<Vec<_>>();
                    match l.name.as_str() {
                        "UID" => r.uid = v.to_string(),
                        "SUMMARY" => r.title = plain(v),
                        "LOCATION" => r.place = plain(v),
                        "X-GOOGLE-CONFERENCE" if v.starts_with("https://") => r.call = v.to_string(),
                        "DTSTART" => (r.start, r.zone) = (when(v), zone()),
                        "DTEND" => (r.end, r.end_zone) = (when(v), zone()),
                        "DURATION" => r.length = Some(length(v)),
                        "RRULE" => r.rule = Rule::read(v),
                        "EXDATE" => r.not.extend(many()),
                        "RDATE" => r.also.extend(many()),
                        "RECURRENCE-ID" => r.instead_of = when(v).map(|w| (w, zone())),
                        "STATUS" => r.off |= v.eq_ignore_ascii_case("CANCELLED"),
                        "ATTENDEE" => {
                            let who = v.to_lowercase();
                            r.off |= !owner.is_empty() && who.trim_start_matches("mailto:") == owner.to_lowercase() && l.param("PARTSTAT") == Some("DECLINED");
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // A time without a known zone means the time here.
    let here = |wall: i64| {
        let guess = wall - (local(wall) - wall);
        wall - (local(guess) - guess)
    };
    let utc = |w: When, zone: &str| match w {
        When::Utc(t) => t,
        When::Day(d) => here(d * DAY),
        When::Wall(t) => zones.get(zone).map_or_else(|| here(t), |z| t - z.ahead(t)),
    };
    let moved: Vec<(&str, i64)> = raws.iter().filter_map(|r| r.instead_of.as_ref().map(|(w, z)| (r.uid.as_str(), utc(*w, z)))).collect();
    let mut out = vec![];
    for r in &raws {
        let Some(start) = r.start else { continue };
        if r.off {
            continue;
        }
        let first = utc(start, &r.zone);
        let long = match (r.end, r.length, start) {
            (Some(When::Day(e)), _, When::Day(s)) => (e - s).max(1) * DAY,
            (Some(e), ..) => (utc(e, if r.end_zone.is_empty() { &r.zone } else { &r.end_zone }) - first).max(0),
            (_, Some(l), _) => l.max(0),
            (.., When::Day(_)) => DAY,
            _ => 0,
        };
        // Every time it starts, in UTC.
        let mut starts: Vec<(i64, When)> = match (&r.rule, r.instead_of.is_some()) {
            (Some(rule), false) => {
                // Repeats follow the clocks of the zone, so they are worked out there.
                let (wall, time) = match start {
                    When::Day(d) => (d, None),
                    When::Wall(t) | When::Utc(t) => (t.div_euclid(DAY), Some(t.rem_euclid(DAY))),
                };
                let make = |d: i64| match (start, time) {
                    (When::Utc(_), Some(t)) => When::Utc(d * DAY + t),
                    (_, Some(t)) => When::Wall(d * DAY + t),
                    _ => When::Day(d),
                };
                rule.all(wall, (from - long).div_euclid(DAY) - 2, to.div_euclid(DAY) + 2)
                    .into_iter()
                    .map(make)
                    .map(|w| (utc(w, &r.zone), w))
                    .filter(|(t, _)| rule.until.is_none_or(|u| *t <= u))
                    .collect()
            }
            _ => vec![(first, start)],
        };
        starts.extend(r.also.iter().map(|(w, z)| (utc(*w, z), *w)));
        for (t, w) in starts {
            let gone = r.instead_of.is_none() && (r.not.iter().any(|(w, z)| utc(*w, z) == t) || moved.contains(&(r.uid.as_str(), t)));
            if gone || t >= to || t + long.max(1) <= from {
                continue;
            }
            let whole_day = matches!(w, When::Day(_));
            let (at, until) = if let When::Day(d) = w { (d * DAY, d * DAY + long) } else { (local(t), local(t + long)) };
            out.push(Event {
                start: t, end: t + long, at, until, whole_day,
                title: if r.title.is_empty() { "Busy".into() } else { r.title.clone() },
                place: r.place.clone(), call: r.call.clone(), uid: r.uid.clone(), from: vec![],
            });
        }
    }
    out.sort_by(|a, b| (a.start, &a.title).cmp(&(b.start, &b.title)));
    out.dedup_by(|a, b| a.uid == b.uid && a.start == b.start);
    Some((name, out))
}

/// "4 pm", "4:30 pm" or "16:30".
pub fn clock(at: i64, full: bool) -> String {
    let (h, m) = (at.rem_euclid(DAY) / 3600, at.rem_euclid(3600) / 60);
    if full {
        return format!("{h:02}:{m:02}");
    }
    let half = if h < 12 { "am" } else { "pm" };
    let h = if h % 12 == 0 { 12 } else { h % 12 };
    if m == 0 { format!("{h} {half}") } else { format!("{h}:{m:02} {half}") }
}

pub const WEEK: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// When something is, next to now: "Today, 4 pm to 5 pm".
pub fn spoken(e: &Event, now: i64, full: bool) -> String {
    let (day, today) = (e.at.div_euclid(DAY), now.div_euclid(DAY));
    let name = match day - today {
        d if d < 0 => String::new(),
        0 => "Today".into(),
        1 => "Tomorrow".into(),
        2..=6 => WEEK[weekday(day) as usize].into(),
        _ => {
            let (_, m, d) = date(day);
            format!("{} {d} {}", &WEEK[weekday(day) as usize][..3], &study::month(m)[..3])
        }
    };
    let last = (e.until - 1).div_euclid(DAY);
    let (_, lm, ld) = date(last);
    if e.whole_day {
        let end = if last > day.max(today) { format!("until {} {ld} {}", &WEEK[weekday(last) as usize][..3], &study::month(lm)[..3]) } else { "all day".into() };
        return if name.is_empty() { if last == today { "Today, last day".into() } else { format!("Now, {end}") } } else { format!("{name}, {end}") };
    }
    if e.at <= now {
        return if last > today { format!("Now, until {} {}", &WEEK[weekday(last) as usize][..3], clock(e.until, full)) } else { format!("Now, until {}", clock(e.until, full)) };
    }
    match (e.at - now + 59) / 60 {
        m if m <= 60 => format!("In {m} min, {}", clock(e.at, full)),
        _ if e.until > e.at && last == day => format!("{name}, {} to {}", clock(e.at, full), clock(e.until, full)),
        _ => format!("{name}, {}", clock(e.at, full)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn india(t: i64) -> i64 {
        t + 19_800
    }
    fn t(y: i64, m: u32, d: u32, h: i64, min: i64) -> i64 {
        days(y, m, d) * DAY + h * 3600 + min * 60
    }
    fn cal(events: &str) -> String {
        format!("BEGIN:VCALENDAR\r\nX-WR-CALNAME:me@college.ac.in\r\nBEGIN:VTIMEZONE\r\nTZID:America/New_York\r\nBEGIN:DAYLIGHT\r\nTZOFFSETFROM:-0500\r\nTZOFFSETTO:-0400\r\nDTSTART:19700308T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=2SU\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:-0400\r\nTZOFFSETTO:-0500\r\nDTSTART:19701101T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=11;BYDAY=1SU\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VTIMEZONE\r\nTZID:Asia/Kolkata\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:+0530\r\nTZOFFSETTO:+0530\r\nDTSTART:19700101T000000\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n{events}END:VCALENDAR\r\n")
    }
    fn starts(events: &str, from: i64, to: i64) -> Vec<String> {
        read(&cal(events), "me@college.ac.in", from, to, &india).unwrap().1.iter().map(|e| {
            let (y, m, d) = date(e.at.div_euclid(DAY));
            format!("{y}-{m:02}-{d:02} {}{}", clock(e.at, true), if e.whole_day { " day" } else { "" })
        }).collect()
    }
    fn ev(body: &str) -> String {
        format!("BEGIN:VEVENT\r\nUID:u1\r\nSUMMARY:Lab\r\n{body}\r\nEND:VEVENT\r\n")
    }

    #[test]
    fn dates_go_both_ways() {
        for d in [-800_000, -1, 0, 59, 60, 10_957, 11_016, 20_820, 47_540] {
            let (y, m, dd) = date(d);
            assert_eq!(days(y, m, dd), d);
        }
        assert_eq!((date(20_820), weekday(20_820)), ((2027, 1, 2), 5)); // a Saturday
    }

    #[test]
    fn single_events() {
        let (a, b) = (t(2027, 1, 2, 0, 0), t(2027, 2, 1, 0, 0));
        assert_eq!(starts(&ev("DTSTART:20270104T043000Z\r\nDTEND:20270104T053000Z"), a, b), ["2027-01-04 10:00"]);
        assert_eq!(starts(&ev("DTSTART;TZID=Asia/Kolkata:20270104T100000\r\nDURATION:PT1H30M"), a, b), ["2027-01-04 10:00"]);
        assert_eq!(starts(&ev("DTSTART;VALUE=DATE:20270105\r\nDTEND;VALUE=DATE:20270107"), a, b), ["2027-01-05 00:00 day"]);
        assert!(starts(&ev("DTSTART:20261201T043000Z\r\nDTEND:20261201T053000Z"), a, b).is_empty(), "over");
        // One that is still going on counts.
        assert_eq!(starts(&ev("DTSTART:20270101T233000Z\r\nDTEND:20270102T013000Z"), t(2027, 1, 2, 1, 0), b).len(), 1);
        assert!(starts(&ev("DTSTART:20270104T043000Z\r\nSTATUS:CANCELLED"), a, b).is_empty());
        assert!(starts(&ev("DTSTART:20270104T043000Z\r\nATTENDEE;CN=\"A: B\";PARTSTAT=DECLINED:mailto:Me@college.ac.in"), a, b).is_empty());
        assert_eq!(starts(&ev("DTSTART:20270104T043000Z\r\nATTENDEE;PARTSTAT=DECLINED:mailto:you@x.com"), a, b).len(), 1);
    }

    #[test]
    fn repeats() {
        let (a, b) = (t(2027, 1, 2, 0, 0), t(2027, 1, 20, 0, 0));
        assert_eq!(
            starts(&ev("DTSTART;TZID=Asia/Kolkata:20250804T090000\r\nDTEND;TZID=Asia/Kolkata:20250804T100000\r\nRRULE:FREQ=WEEKLY;BYDAY=MO,WE;UNTIL=20270113T182959Z\r\nEXDATE;TZID=Asia/Kolkata:20270106T090000"), a, b),
            ["2027-01-04 09:00", "2027-01-11 09:00", "2027-01-13 09:00"]
        );
        // Every other week, from the right week.
        assert_eq!(starts(&ev("DTSTART;TZID=Asia/Kolkata:20261222T090000\r\nRRULE:FREQ=WEEKLY;INTERVAL=2"), a, b), ["2027-01-05 09:00", "2027-01-19 09:00"]);
        assert_eq!(starts(&ev("DTSTART;TZID=Asia/Kolkata:20270101T090000\r\nRRULE:FREQ=DAILY;COUNT=4"), a, b), ["2027-01-02 09:00", "2027-01-03 09:00", "2027-01-04 09:00"]);
        // The last Friday, the 31st only where there is one, and a birthday.
        let y = t(2027, 7, 1, 0, 0);
        assert_eq!(starts(&ev("DTSTART;TZID=Asia/Kolkata:20260130T180000\r\nRRULE:FREQ=MONTHLY;BYDAY=-1FR"), a, t(2027, 3, 1, 0, 0)), ["2027-01-29 18:00", "2027-02-26 18:00"]);
        assert_eq!(starts(&ev("DTSTART;TZID=Asia/Kolkata:20260131T180000\r\nRRULE:FREQ=MONTHLY"), a, y), ["2027-01-31 18:00", "2027-03-31 18:00", "2027-05-31 18:00"]);
        assert_eq!(starts(&ev("DTSTART;VALUE=DATE:20050203\r\nRRULE:FREQ=YEARLY"), a, y), ["2027-02-03 00:00 day"]);
        assert_eq!(starts(&ev("DTSTART;TZID=Asia/Kolkata:20260101T080000\r\nRRULE:FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1"), a, t(2027, 3, 1, 0, 0)), ["2027-01-29 08:00", "2027-02-26 08:00"]);
    }

    #[test]
    fn one_of_a_series_was_moved() {
        let text = ev("DTSTART;TZID=Asia/Kolkata:20270104T090000\r\nRRULE:FREQ=DAILY;COUNT=3") + &ev("RECURRENCE-ID;TZID=Asia/Kolkata:20270105T090000\r\nDTSTART;TZID=Asia/Kolkata:20270105T160000");
        assert_eq!(starts(&text, t(2027, 1, 2, 0, 0), t(2027, 2, 1, 0, 0)), ["2027-01-04 09:00", "2027-01-05 16:00", "2027-01-06 09:00"]);
        let text = ev("DTSTART;TZID=Asia/Kolkata:20270104T090000\r\nRRULE:FREQ=DAILY;COUNT=2") + &ev("RECURRENCE-ID;TZID=Asia/Kolkata:20270105T090000\r\nDTSTART;TZID=Asia/Kolkata:20270105T090000\r\nSTATUS:CANCELLED");
        assert_eq!(starts(&text, t(2027, 1, 2, 0, 0), t(2027, 2, 1, 0, 0)), ["2027-01-04 09:00"]);
    }

    #[test]
    fn summer_time_elsewhere() {
        // 10 am in New York is 8:30 pm here in winter and 7:30 pm in summer.
        let list = starts(&ev("DTSTART;TZID=America/New_York:20270301T100000\r\nRRULE:FREQ=WEEKLY"), t(2027, 3, 1, 0, 0), t(2027, 3, 24, 0, 0));
        assert_eq!(list, ["2027-03-01 20:30", "2027-03-08 20:30", "2027-03-15 19:30", "2027-03-22 19:30"]);
    }

    #[test]
    fn text_is_cleaned_and_other_things_are_refused() {
        let text = cal("BEGIN:VEVENT\r\nDTSTART:20270104T043000Z\r\nSUMMARY:Viva\\, room\r\n  5\\nbring file\r\nX-GOOGLE-CONFERENCE:https://meet.google.com/abc\r\nBEGIN:VALARM\r\nSUMMARY:no\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\nEND:VEVENT\r\n");
        let (name, list) = read(&text, "", 0, i64::MAX / 4, &india).unwrap();
        assert_eq!((name.as_str(), list[0].title.as_str(), list[0].call.as_str()), ("me@college.ac.in", "Viva, room 5 bring file", "https://meet.google.com/abc"));
        assert!(read("<!doctype html>", "", 0, 9, &india).is_none());
        for bad in ["BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:2027\nRRULE:FREQ=WEEKLY;BYDAY=é;INTERVAL=0\nEND:VEVENT", "BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:20271399T999999\nEND:VEVENT\nEND:X"] {
            assert!(read(bad, "", 0, 99, &india).unwrap().1.is_empty());
        }
    }

    #[test]
    fn says_when() {
        let now = t(2027, 1, 2, 22, 8);
        let e = |at: i64, until: i64, whole_day: bool| spoken(&Event { at, until, whole_day, ..Default::default() }, now, false);
        assert_eq!(e(now + 720, now + 4000, false), "In 12 min, 10:20 pm");
        assert_eq!(e(t(2027, 1, 3, 9, 0), t(2027, 1, 3, 10, 30), false), "Tomorrow, 9 am to 10:30 am");
        assert_eq!(e(t(2027, 1, 2, 21, 0), t(2027, 1, 2, 23, 0), false), "Now, until 11 pm");
        assert_eq!(e(t(2027, 1, 6, 0, 0), t(2027, 1, 7, 0, 0), true), "Wednesday, all day");
        assert_eq!(e(t(2027, 2, 3, 0, 0), t(2027, 2, 4, 0, 0), true), "Wed 3 Feb, all day");
        assert_eq!(e(t(2027, 1, 1, 0, 0), t(2027, 1, 5, 0, 0), true), "Now, until Mon 4 Jan");
        assert_eq!(e(t(2027, 1, 1, 0, 0), t(2027, 1, 3, 0, 0), true), "Today, last day");
    }
}
