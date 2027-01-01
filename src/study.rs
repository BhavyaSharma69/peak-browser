//! Small tools: the calculator, citations, the command bar's search, notes,
//! battery reading and YouTube sponsor times.

use crate::core::{self, Page};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- calculator

struct Calc<'a> {
    s: &'a [u8],
    i: usize,
    depth: u32,
}

/// Works out a formula. Knows common functions and physics constants (SI).
pub fn calculate(text: &str) -> Option<f64> {
    let t = text.trim().trim_start_matches('=').replace('×', "*").replace(['÷'], "/").replace('−', "-").replace('π', "pi").replace('√', "sqrt ");
    if t.is_empty() || t.len() > 200 || !t.is_ascii() {
        return None;
    }
    let mut c = Calc { s: t.as_bytes(), i: 0, depth: 0 };
    let v = c.sum()?;
    c.space();
    (c.i == c.s.len() && v.is_finite()).then_some(v)
}

/// True for text that is clearly a formula and not something to search for.
pub fn is_formula(text: &str) -> bool {
    let t = text.trim();
    let sure = t.starts_with('=') || t.contains(['*', '^', '+', '×', '√']) || t.contains('(') && t.contains(')');
    sure && t.bytes().any(|b| b.is_ascii_digit() || b == b'(') && calculate(t).is_some()
}

pub fn show_number(v: f64) -> String {
    let a = v.abs();
    if a != 0.0 && !(1e-4..1e12).contains(&a) {
        let s = format!("{v:.8e}");
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m };
        return format!("{m}e{e}");
    }
    let s = format!("{v:.10}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

impl Calc<'_> {
    fn space(&mut self) {
        while self.s.get(self.i) == Some(&b' ') {
            self.i += 1;
        }
    }
    fn eat(&mut self, c: u8) -> bool {
        self.space();
        let yes = self.s.get(self.i) == Some(&c);
        self.i += yes as usize;
        yes
    }
    fn sum(&mut self) -> Option<f64> {
        self.depth += 1;
        if self.depth > 60 {
            return None;
        }
        let mut v = self.product()?;
        loop {
            if self.eat(b'+') {
                v += self.product()?;
            } else if self.eat(b'-') {
                v -= self.product()?;
            } else {
                self.depth -= 1;
                return Some(v);
            }
        }
    }
    fn product(&mut self) -> Option<f64> {
        let mut v = self.sign()?;
        loop {
            self.space();
            if self.eat(b'*') {
                v *= self.sign()?;
            } else if self.eat(b'/') {
                v /= self.sign()?;
            } else if self.s.get(self.i).is_some_and(|c| *c == b'(' || c.is_ascii_alphabetic()) {
                v *= self.power()?; // 2pi, 3(4+1)
            } else {
                return Some(v);
            }
        }
    }
    fn sign(&mut self) -> Option<f64> {
        let mut minus = false;
        loop {
            if self.eat(b'-') {
                minus = !minus;
            } else if !self.eat(b'+') {
                break;
            }
        }
        let v = self.power()?;
        Some(if minus { -v } else { v })
    }
    fn power(&mut self) -> Option<f64> {
        self.depth += 1;
        if self.depth > 60 {
            return None;
        }
        let mut v = self.atom()?;
        while self.eat(b'!') {
            if v < 0.0 || v.fract() != 0.0 || v > 170.0 {
                return None;
            }
            v = (1..=v as u32).map(f64::from).product();
        }
        if self.eat(b'^') || self.s[self.i.min(self.s.len())..].starts_with(b"**") && { self.i += 2; true } {
            v = v.powf(self.sign()?);
        }
        self.depth -= 1;
        Some(v)
    }
    fn atom(&mut self) -> Option<f64> {
        if self.eat(b'(') {
            let v = self.sum()?;
            return self.eat(b')').then_some(v);
        }
        self.space();
        let start = self.i;
        let at = |i: usize| self.s.get(i).copied().unwrap_or(0);
        if at(start).is_ascii_digit() || at(start) == b'.' {
            let mut i = start;
            while at(i).is_ascii_digit() || at(i) == b'.' {
                i += 1;
            }
            // 6.02e23, but not "2e" or "2 exp"
            if matches!(at(i), b'e' | b'E') {
                let j = if matches!(at(i + 1), b'+' | b'-') { i + 2 } else { i + 1 };
                if at(j).is_ascii_digit() {
                    i = j;
                    while at(i).is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let v = std::str::from_utf8(&self.s[start..i]).ok()?.parse().ok();
            self.i = i;
            return v;
        }
        let mut i = start;
        while at(i).is_ascii_alphanumeric() {
            i += 1;
        }
        let name = std::str::from_utf8(&self.s[start..i]).ok()?.to_string();
        self.i = i;
        if self.s.get(i) == Some(&b'(') || name == "sqrt" {
            let x = if self.eat(b'(') {
                let v = self.sum()?;
                self.eat(b')').then_some(v)?
            } else {
                self.atom()?
            };
            let f: fn(f64) -> f64 = match name.as_str() {
                "sqrt" => f64::sqrt, "cbrt" => f64::cbrt, "sin" => f64::sin, "cos" => f64::cos, "tan" => f64::tan,
                "asin" => f64::asin, "acos" => f64::acos, "atan" => f64::atan, "sinh" => f64::sinh, "cosh" => f64::cosh,
                "tanh" => f64::tanh, "ln" => f64::ln, "log" | "log10" => f64::log10, "log2" => f64::log2, "exp" => f64::exp,
                "abs" => f64::abs, "floor" => f64::floor, "ceil" => f64::ceil, "round" => f64::round,
                "deg" => f64::to_degrees, "rad" => f64::to_radians,
                _ => return None,
            };
            return Some(f(x));
        }
        Some(match name.as_str() {
            "pi" => std::f64::consts::PI, "e" => std::f64::consts::E,
            "c" => 299_792_458.0, "g" => 9.80665, "G" => 6.674_30e-11, "h" => 6.626_070_15e-34, "hbar" => 1.054_571_817e-34,
            "kB" | "k" => 1.380_649e-23, "qe" | "q" => 1.602_176_634e-19, "NA" => 6.022_140_76e23, "R" => 8.314_462_618,
            "eps0" => 8.854_187_818_8e-12, "mu0" => 1.256_637_061_27e-6, "me" => 9.109_383_713_9e-31, "mp" => 1.672_621_925_95e-27,
            _ => return None,
        })
    }
}

// ---------------------------------------------------------------- dates

/// Year, month and day from seconds since 1970.
pub fn date(t: u64) -> (i64, u32, u32) {
    let z = (t / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m as u32, (doy - (153 * mp + 2) / 5 + 1) as u32)
}

const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn month(m: u32) -> &'static str {
    MONTHS[(m as usize).clamp(1, 12) - 1]
}

pub fn show_date(t: u64) -> String {
    let (y, m, d) = date(t);
    format!("{d} {} {y}", MONTHS[m as usize - 1])
}

// ---------------------------------------------------------------- citations

/// What cite.js finds on a page.
#[derive(Clone, Default, Deserialize, Debug)]
#[serde(default)]
pub struct Source {
    pub title: String,
    pub authors: Vec<String>,
    /// As the page writes it: "2026/03/01", "2026-03-01T…" or "2026".
    pub date: String,
    pub site: String,
    pub journal: String,
    pub volume: String,
    pub issue: String,
    pub first: String,
    pub last: String,
    pub doi: String,
    pub url: String,
}

fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// ("Griffiths", "David J.") from "David J. Griffiths" or "Griffiths, David J."
fn name(a: &str) -> (String, String) {
    let a = clean(a);
    match a.split_once(", ") {
        Some((l, f)) => (l.into(), f.into()),
        None => a.rsplit_once(' ').map_or((a.clone(), String::new()), |(f, l)| (l.into(), f.into())),
    }
}

fn ymd(date: &str) -> Option<(i32, Option<u32>, Option<u32>)> {
    let mut p = date.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty());
    let y: i32 = p.next()?.parse().ok().filter(|y| (1000..3000).contains(y))?;
    let m = p.next().and_then(|m| m.parse().ok()).filter(|m| (1..=12).contains(m));
    let d = m.and(p.next()).and_then(|d| d.parse().ok()).filter(|d| (1..=31).contains(d));
    Some((y, m, d))
}

pub fn bibtex(s: &Source, now: u64) -> String {
    let tex = |t: &str| {
        clean(t).chars().fold(String::new(), |mut o, c| {
            match c {
                '&' | '%' | '$' | '#' | '_' => o.extend(['\\', c]),
                '{' | '}' | '\\' => {}
                c => o.push(c),
            }
            o
        })
    };
    let year = ymd(&s.date).map(|d| d.0);
    let who = s.authors.first().map_or(s.site.clone(), |a| name(a).0);
    let word = clean(&s.title).split(' ').find(|w| w.len() > 3).unwrap_or("page").to_string();
    let key: String = format!("{who}{}{word}", year.map_or(String::new(), |y| y.to_string()))
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_lowercase();
    let article = !s.journal.is_empty();
    let authors = s.authors.iter().map(|a| { let (l, f) = name(a); if f.is_empty() { format!("{{{}}}", tex(&l)) } else { format!("{}, {}", tex(&l), tex(&f)) } }).collect::<Vec<_>>();
    let (y, m, d) = date(now);
    let pages = if s.last.is_empty() { s.first.clone() } else { format!("{}--{}", s.first, s.last) };
    let mut f = vec![("title", format!("{{{}}}", tex(&s.title)))];
    let who = if authors.is_empty() { format!("{{{}}}", tex(&s.site)) } else { authors.join(" and ") };
    f.push(("author", who));
    f.push(("year", year.map_or(String::new(), |y| y.to_string())));
    if article {
        f.push(("journal", tex(&s.journal)));
        f.push(("volume", tex(&s.volume)));
        f.push(("number", tex(&s.issue)));
        f.push(("pages", tex(&pages)));
    }
    f.push(("doi", s.doi.clone()));
    f.push(("url", s.url.replace(['{', '}'], "")));
    if !article {
        f.push(("note", format!("Accessed {y}-{m:02}-{d:02}")));
    }
    let lines: Vec<String> = f.into_iter().filter(|(_, v)| !v.is_empty() && v != "{}").map(|(k, v)| format!("  {k} = {{{v}}}")).collect();
    format!("@{}{{{},\n{}\n}}", if article { "article" } else { "misc" }, if key.is_empty() { "page" } else { &key }, lines.join(",\n"))
}

pub fn apa(s: &Source) -> String {
    let people: Vec<String> = s
        .authors
        .iter()
        .map(|a| {
            let (last, first) = name(a);
            let initials: Vec<String> = first.split([' ', '.', '-']).filter_map(|w| w.chars().next()).map(|c| format!("{}.", c.to_uppercase())).collect();
            if initials.is_empty() { last } else { format!("{last}, {}", initials.join(" ")) }
        })
        .collect();
    let who = match people.len() {
        0 => clean(&s.site),
        1 => people[0].clone(),
        2..=20 => format!("{}, & {}", people[..people.len() - 1].join(", "), people[people.len() - 1]),
        n => format!("{}, … {}", people[..19].join(", "), people[n - 1]),
    };
    let when = match ymd(&s.date) {
        None => "n.d.".into(),
        Some((y, Some(m), Some(d))) if s.journal.is_empty() => format!("{y}, {} {d}", MONTHS[m as usize - 1]),
        Some((y, Some(m), None)) if s.journal.is_empty() => format!("{y}, {}", MONTHS[m as usize - 1]),
        Some((y, ..)) => y.to_string(),
    };
    let stop = |t: &str| if t.ends_with(['.', '?', '!']) { t.to_string() } else { format!("{t}.") };
    let mut out = format!("{} ({when}). {}", stop(&who), stop(&clean(&s.title)));
    if !s.journal.is_empty() {
        out += &format!(" {}", clean(&s.journal));
        if !s.volume.is_empty() {
            out += &format!(", {}", s.volume);
            if !s.issue.is_empty() {
                out += &format!("({})", s.issue);
            }
        }
        if !s.first.is_empty() {
            out += &format!(", {}", s.first);
            if !s.last.is_empty() {
                out += &format!("–{}", s.last);
            }
        }
        out += ".";
    } else if !s.site.is_empty() && !people.is_empty() {
        out += &format!(" {}.", clean(&s.site));
    }
    out + " " + &if s.doi.is_empty() { s.url.clone() } else { format!("https://doi.org/{}", s.doi) }
}

// ---------------------------------------------------------------- command bar

/// How well `what` matches the words typed. 0 is no match.
pub fn score(what: &str, typed: &str) -> u32 {
    let w = what.to_lowercase();
    let t = typed.trim().to_lowercase();
    if t.is_empty() {
        return 1;
    }
    let starts = |w: &str, t: &str| w.starts_with(t) || w.match_indices(t).any(|(i, _)| !w[..i].ends_with(char::is_alphanumeric));
    if w.starts_with(&t) {
        return 100;
    }
    if starts(&w, &t) {
        return 80;
    }
    if t.split_whitespace().all(|p| starts(&w, p)) {
        return 60;
    }
    if t.len() > 2 && t.split_whitespace().all(|p| w.contains(p)) {
        return 40;
    }
    // First letters: "ot" for "Open Tab".
    let initials: String = w.split(|c: char| !c.is_alphanumeric()).filter_map(|x| x.chars().next()).collect();
    if t.len() > 1 && initials.starts_with(&t) { 30 } else { 0 }
}

// ---------------------------------------------------------------- notes, reading list, page memory

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Note {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub time: u64,
    /// The marked text, and what is around it to find the right place again.
    pub quote: String,
    pub before: String,
    pub after: String,
    pub note: String,
}

/// The address notes belong to: no tracking, no position in the page.
pub fn note_key(url: &str) -> String {
    let u = core::lasting(url);
    let u = core::clean_link(&u).unwrap_or(u);
    u.split('#').next().unwrap_or("").to_string()
}

pub fn notes_markdown(notes: &[Note]) -> String {
    let mut out = String::from("# Notes from Peak\n");
    let mut seen: Vec<&str> = vec![];
    for n in notes {
        if seen.contains(&n.url.as_str()) {
            continue;
        }
        seen.push(&n.url);
        let title = clean(&n.title).replace(['[', ']'], "");
        out += &format!("\n## [{}]({})\n", if title.is_empty() { &n.url } else { &title }, n.url);
        for m in notes.iter().filter(|m| m.url == n.url) {
            out += &format!("\n> {}\n", clean(&m.quote));
            if !m.note.trim().is_empty() {
                out += &format!("\n{}\n", m.note.trim());
            }
        }
    }
    out
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Article {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub time: u64,
    pub html: String,
}

/// One line per page you read.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Read {
    pub url: String,
    pub title: String,
    pub time: u64,
    pub text: String,
}

/// Searches the page memory, newest first. Gives the page and the words around the match.
pub fn search_read(file: &str, typed: &str, most: usize) -> Vec<(Page, String)> {
    let words: Vec<String> = typed.to_lowercase().split_whitespace().map(Into::into).collect();
    let mut out: Vec<(Page, String)> = vec![];
    if words.is_empty() {
        return out;
    }
    for line in file.lines().rev() {
        let Ok(r) = serde_json::from_str::<Read>(line) else { continue };
        if out.iter().any(|(p, _)| p.url == r.url) {
            continue;
        }
        let low = format!("{} {}", r.title, r.text).to_lowercase();
        if !words.iter().all(|w| low.contains(w)) {
            continue;
        }
        let chars: Vec<char> = r.text.chars().collect();
        let low: Vec<char> = chars.iter().map(|c| c.to_lowercase().next().unwrap_or(*c)).collect();
        let first: Vec<char> = words[0].chars().collect();
        let at = low.windows(first.len()).position(|w| w == first).unwrap_or(0);
        let from = at.saturating_sub(60);
        let bit: String = chars[from..(at + 140).min(chars.len())].iter().collect();
        let bit = format!("{}{}…", if from > 0 { "…" } else { "" }, clean(&bit));
        out.push((Page { time: r.time, ..Page::new(&r.url, &r.title) }, bit));
        if out.len() >= most {
            break;
        }
    }
    out
}

/// Keeps the newest `most` pages, one line for each address.
pub fn compact_read(file: &str, most: usize) -> String {
    let mut seen = std::collections::HashSet::new();
    let mut keep: Vec<&str> = file
        .lines()
        .rev()
        .filter(|l| serde_json::from_str::<Read>(l).is_ok_and(|r| seen.insert(r.url)))
        .take(most)
        .collect();
    keep.reverse();
    keep.iter().map(|l| format!("{l}\n")).collect()
}

/// Pages whose text should not be remembered.
pub fn too_private(url: &str) -> bool {
    let host = core::site(url).unwrap_or_default();
    core::google_app(url).is_some()
        || ["mail", "bank", "pay", "netbanking", "accounts", "login", "auth", "webmail"].iter().any(|w| host.split(['.', '-']).any(|p| p.starts_with(w)))
}

// ---------------------------------------------------------------- battery, sponsors

/// (percent, on battery) from `pmset -g batt`.
pub fn battery(text: &str) -> Option<(u32, bool)> {
    let percent = text.split('%').next()?.rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
    Some((percent, text.contains("'Battery Power'")))
}

pub fn video_id(url: &str) -> Option<String> {
    let u = core::lasting(url);
    let p = core::light_video(&u)?;
    Some(p.split("/embed/").nth(1)?.split('?').next()?.to_string())
}

/// The first four characters of the scrambled ID, which many videos share.
pub fn sponsor_prefix(id: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(id.as_bytes())[..2].iter().map(|b| format!("{b:02x}")).collect()
}

/// The parts to skip in this video, from SponsorBlock's answer for a prefix.
pub fn sponsor_parts(json: &str, id: &str) -> Vec<(f64, f64)> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let mut out = vec![];
    for video in v.as_array().into_iter().flatten().filter(|v| v["videoID"] == id) {
        for s in video["segments"].as_array().into_iter().flatten() {
            if let (Some(a), Some(b)) = (s["segment"][0].as_f64(), s["segment"][1].as_f64()) {
                if a >= 0.0 && b > a + 0.5 && s["actionType"].as_str().unwrap_or("skip") == "skip" {
                    out.push((a, b));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculator() {
        let c = |t: &str| calculate(t).map(show_number);
        for (t, want) in [("1+2*3", "7"), ("(1+2)*3", "9"), ("2^3^2", "512"), ("-2^2", "-4"), ("2^-1", "0.5"), ("sqrt(2)*9.81", "13.8734350469"), ("5!", "120"),
            ("2pi", "6.2831853072"), ("1/3", "0.3333333333"), ("= 6.02e23 / 2", "3.01e23"), ("sin(pi/2)", "1"), ("log(1000)", "3"), ("c^2", "8.98755179e16"), ("3(4+1)", "15"), ("√16", "4"), ("0.1+0.2", "0.3"), ("10%", ""), ("2**3", "8"), ("rad(180)/pi", "1")] {
            assert_eq!(c(t).unwrap_or_default(), want, "{t}");
        }
        for bad in ["", "1+", "(1", "foo(2)", "1 2", "1/0", "alert(1)", &"(".repeat(150), &"-".repeat(199), "171!"] {
            assert!(calculate(bad).is_none(), "{bad}");
        }
        for yes in ["2*3", "sqrt(2)", "=24/7", "1+1", "(3-1)/2"] {
            assert!(is_formula(yes), "{yes}");
        }
        for no in ["24/7", "c++", "2024-25", "iphone 13", "what is (this)", "e", "covid-19", "a*", "C"] {
            assert!(!is_formula(no), "{no}");
        }
    }

    #[test]
    fn dates() {
        assert_eq!(date(0), (1970, 1, 1));
        assert_eq!(date(1_798_761_600), (2027, 1, 1));
        assert_eq!(date(951_782_400), (2000, 2, 29));
        assert_eq!(show_date(1_798_761_600), "1 January 2027");
    }

    #[test]
    fn citing() {
        let p = Source { title: "On the {Electrodynamics} of Moving Bodies & 50% more".into(), authors: vec!["Albert Einstein".into(), "Curie, Marie".into()], date: "1905/06/30".into(),
            journal: "Annalen der Physik".into(), volume: "17".into(), issue: "10".into(), first: "891".into(), last: "921".into(), doi: "10.1002/andp.19053221004".into(), url: "https://x.org/a".into(), ..Default::default() };
        let b = bibtex(&p, 1_798_761_600);
        assert!(b.starts_with("@article{einstein1905electrodynamics,"), "{b}");
        assert!(b.contains("author = {Einstein, Albert and Curie, Marie}") && b.contains("pages = {891--921}") && b.contains("Bodies \\& 50\\% more"), "{b}");
        assert_eq!(b.matches('{').count(), b.matches('}').count());
        assert_eq!(apa(&p), "Einstein, A., & Curie, M. (1905). On the {Electrodynamics} of Moving Bodies & 50% more. Annalen der Physik, 17(10), 891–921. https://doi.org/10.1002/andp.19053221004");
        let w = Source { title: "Hello".into(), site: "Example".into(), url: "https://e.com/".into(), date: "2026-03-05T10:00:00Z".into(), ..Default::default() };
        assert_eq!(apa(&w), "Example. (2026, March 5). Hello. https://e.com/");
        assert!(bibtex(&w, 1_798_761_600).contains("note = {Accessed 2027-01-01}"));
        assert!(apa(&Source { title: "T".into(), ..w }).contains("Example"));
        assert!(apa(&Source::default()).contains("n.d."));
    }

    #[test]
    fn matching() {
        assert!(score("YouTube - lofi", "you") > score("Watch YouTube", "you"));
        assert!(score("Watch YouTube", "you") > score("Byoung", "you"));
        assert!(score("Close Other Tabs", "other close") > 0);
        assert!(score("New Private Tab", "npt") > 0);
        assert_eq!(score("Settings", "zzz"), 0);
    }

    #[test]
    fn page_memory() {
        let line = |u: &str, t: &str| serde_json::to_string(&Read { url: u.into(), title: "T".into(), time: 1, text: t.into() }).unwrap() + "\n";
        let f = line("https://a.com", "old text about magnets") + &line("https://b.com", &("x ".repeat(100) + "the Poynting Vector is energy flow")) + "broken\n" + &line("https://a.com", "new text about İstanbul gauge");
        let r = search_read(&f, "poynting vector", 5);
        assert_eq!(r.len(), 1);
        assert!(r[0].1.contains("Poynting Vector is energy") && r[0].1.starts_with('…'), "{}", r[0].1);
        assert!(search_read(&f, "magnets", 5).len() == 1 && search_read(&f, "gauge", 5)[0].1.contains("gauge"));
        let c = compact_read(&f, 10);
        assert_eq!(c.lines().count(), 2);
        assert!(!c.contains("magnets"));
        assert!(too_private("https://netbanking.hdfcbank.com/x") && too_private("https://mail.google.com/mail/u/0/") && !too_private("https://arxiv.org/abs/1"));
    }

    #[test]
    fn notes() {
        let n = |u: &str, q: &str, t: &str| Note { url: u.into(), title: "A [b]".into(), quote: q.into(), note: t.into(), ..Default::default() };
        let m = notes_markdown(&[n("https://a.com", "one\n two", ""), n("https://b.com", "x", "mine"), n("https://a.com", "three", "")]);
        assert_eq!(m.matches("## [A b](https://a.com)").count(), 1);
        assert!(m.contains("> one two\n\n> three") && m.contains("> x\n\nmine"));
        assert_eq!(note_key("https://a.com/x?utm_source=1&b=2#top"), "https://a.com/x?b=2");
    }

    #[test]
    fn battery_and_sponsors() {
        let t = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=123)\t18%; discharging; 1:10 remaining present: true\n";
        assert_eq!(battery(t), Some((18, true)));
        assert_eq!(battery("Now drawing from 'AC Power'\n -InternalBattery-0\t100%; charged;"), Some((100, false)));
        assert_eq!(battery("no battery"), None);
        assert_eq!(video_id("https://youtu.be/dQw4w9WgXcQ?t=4").as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(video_id("https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?autoplay=1").as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(sponsor_prefix("dQw4w9WgXcQ").len(), 4);
        let j = r#"[{"videoID":"other","segments":[{"segment":[1,9]}]},{"videoID":"abc","segments":[{"segment":[10.5,60],"actionType":"skip"},{"segment":[5,5.1]},{"segment":[70,80],"actionType":"mute"}]}]"#;
        assert_eq!(sponsor_parts(j, "abc"), [(10.5, 60.0)]);
        assert!(sponsor_parts("Not Found", "abc").is_empty());
    }
}
