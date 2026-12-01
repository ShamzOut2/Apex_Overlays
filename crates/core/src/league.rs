//! League builder: user-defined classes that override iRacing's car classes,
//! plus per-driver display overrides.

use crate::config::{League, LeagueClass, LeagueTeam};
use crate::model::Driver;

#[derive(Debug, Clone, PartialEq)]
pub struct ClassKey {
    pub id: String,
    pub name: String,
    pub color: u32,
    /// Lower sorts first (faster classes first for iRacing classes).
    pub order: f32,
}

#[derive(Default, Clone)]
pub struct Resolver {
    league: Option<League>,
}

impl Resolver {
    pub fn new(mut league: Option<League>) -> Self {
        // A league file from before 1.5.3 (secondary classes) works as it did.
        if let Some(l) = &mut league {
            l.upgrade_roles();
        }
        Self { league }
    }

    pub fn league(&self) -> Option<&League> {
        self.league.as_ref()
    }

    pub fn league_name(&self) -> Option<&str> {
        self.league.as_ref().map(|l| l.name.as_str())
    }

    pub fn class_of(&self, d: &Driver) -> ClassKey {
        let iracing = || ClassKey {
            id: format!("ir{}", d.class_id),
            name: if d.class_name.is_empty() { d.car_short.clone() } else { d.class_name.clone() },
            color: d.class_color,
            order: 1000.0 + if d.class_est_lap > 0.0 { d.class_est_lap } else { 999.0 },
        };
        let Some(league) = &self.league else { return iracing() };
        let key = |i: usize, c: &LeagueClass| ClassKey {
            id: format!("lg{}", c.id),
            name: c.name.clone(),
            color: parse_color(&c.color).unwrap_or(0xffffff),
            order: i as f32,
        };
        // A main class picked for the driver on the league roster wins over the rules; "—"
        // picked there is no main class at all.
        if let Some(o) = league.driver_overrides.iter().find(|o| o.customer_id == d.user_id && !o.class_id.is_empty()) {
            if o.class_id == NO_CLASS {
                return ClassKey { id: "none".into(), name: "No class".into(), color: 0x888888, order: 950.0 };
            }
            if let Some((i, c)) = league.classes.iter().enumerate().find(|(_, c)| c.id == o.class_id) {
                return key(i, c);
            }
        }
        // A class tag in front of the name, "(P) Dave Price": the class it names.
        if let Some((i, c)) = class_from_tag(&league.classes, &d.name) {
            return key(i, c);
        }
        for (i, c) in league.classes.iter().enumerate() {
            if matches(c, d) {
                return key(i, c);
            }
        }
        if league.fallback == "other" {
            ClassKey { id: "other".into(), name: "Other".into(), color: 0x888888, order: 900.0 }
        } else {
            iracing()
        }
    }

    /// The driver's secondary class (picked for them on the roster, from any of the league's
    /// classes), if they have one.
    pub fn secondary_of(&self, d: &Driver) -> Option<ClassKey> {
        let league = self.league.as_ref()?;
        let o = league.driver_overrides.iter().find(|o| o.customer_id == d.user_id && !o.class2_id.is_empty())?;
        let (i, c) = league.classes.iter().enumerate().find(|(_, c)| c.id == o.class2_id)?;
        Some(ClassKey { id: format!("lg{}", c.id), name: c.name.clone(), color: parse_color(&c.color).unwrap_or(0xffffff), order: i as f32 })
    }

    /// League car number for a driver, if the roster sets one.
    pub fn car_number(&self, d: &Driver) -> String {
        self.league
            .as_ref()
            .and_then(|l| l.driver_overrides.iter().find(|o| o.customer_id == d.user_id && !o.car_number.trim().is_empty()))
            .map(|o| o.car_number.trim().to_string())
            .unwrap_or_else(|| d.car_number.clone())
    }

    /// The league team a driver races for: by the team name shown for them (their roster
    /// row's, else iRacing's), ignoring case and spaces at the ends.
    pub fn team_of(&self, team_name: &str) -> Option<&LeagueTeam> {
        let name = team_name.trim();
        if name.is_empty() {
            return None;
        }
        self.league.as_ref()?.teams.iter().find(|t| t.name.trim().eq_ignore_ascii_case(name))
    }

    /// (display name, team name, hidden)
    pub fn display(&self, d: &Driver) -> (String, String, bool) {
        let strip = self.league.as_ref().is_some_and(|l| l.strip_name_class);
        let clean = |n: &str| if strip { strip_name_class(n) } else { n.to_string() };
        if let Some(o) = self.league.as_ref().and_then(|l| l.driver_overrides.iter().find(|o| o.customer_id == d.user_id)) {
            let name = if o.display_name.is_empty() { clean(&d.name) } else { o.display_name.clone() };
            let team = if o.team_name.is_empty() { d.team_name.clone() } else { o.team_name.clone() };
            // No class at all ("—" and no 2nd class): off the overlays unless the league shows them.
            let unclassed = o.class_id == NO_CLASS && o.class2_id.is_empty() && !self.league.as_ref().is_some_and(|l| l.show_unclassed);
            return (name, team, o.hidden || unclassed);
        }
        (clean(&d.name), d.team_name.clone(), false)
    }
}

/// A roster's "—" in the Class column: no main class, whatever the rules say.
pub const NO_CLASS: &str = "-";

/// The class a tag in a driver's name puts them in: "(P) Dave Price", "Dave Price (PA)". The
/// tag names the class (its name, or an entry in its iRacing classes), or its initials: P is
/// Pro, SP Semi-Pro, PA Pro-Am, AM Am, G Gold, S Silver, B Bronze.
fn class_from_tag<'a>(classes: &'a [LeagueClass], name: &str) -> Option<(usize, &'a LeagueClass)> {
    let start = name.find('(')?;
    let end = start + name[start..].find(')')?;
    let tag: String = name[start + 1..end].chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase();
    if tag.is_empty() {
        return None;
    }
    let squash = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase();
    let initials = |s: &str| {
        let words: Vec<&str> = s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        // "Am" is AM, not A: a one-word name is its first two letters as well.
        match words.as_slice() {
            [one] => vec![one.chars().take(1).collect::<String>().to_uppercase(), one.chars().take(2).collect::<String>().to_uppercase()],
            many => vec![many.iter().filter_map(|w| w.chars().next()).collect::<String>().to_uppercase()],
        }
    };
    let by = |f: &dyn Fn(&LeagueClass) -> bool| classes.iter().enumerate().find(|(_, c)| f(c));
    by(&|c| squash(&c.name) == tag || c.rules.iracing_class_names.iter().any(|n| squash(n) == tag)).or_else(|| by(&|c| initials(&c.name).contains(&tag)))
}

/// A name without the class tags leagues add in brackets: "(P) Max Power", "(PA)Max Power"
/// and "Max Power (P)" all become "Max Power". A name that is only a tag is kept.
pub fn strip_name_class(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut depth = 0;
    for ch in name.chars() {
        match ch {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.is_empty() {
        name.trim().to_string()
    } else {
        out
    }
}

fn matches(c: &LeagueClass, d: &Driver) -> bool {
    let r = &c.rules;
    r.car_ids.contains(&d.car_id)
        || r.customer_ids.contains(&d.user_id)
        || r.iracing_class_ids.contains(&d.class_id)
        || r.iracing_class_names.iter().any(|p| !d.class_name.is_empty() && glob(p, &d.class_name))
        || r.car_numbers.iter().any(|n| n.trim() == d.car_number)
        || r.car_names.iter().any(|p| glob(p, &d.car_name) || glob(p, &d.car_short) || glob(p, &d.car_path))
        || r.team_names.iter().any(|p| glob(p, &d.team_name))
        || r.driver_names.iter().any(|p| glob(p, &d.name))
}

pub fn parse_color(s: &str) -> Option<u32> {
    let h = s.trim().trim_start_matches('#').trim_start_matches("0x");
    match h.len() {
        6 => u32::from_str_radix(h, 16).ok(),
        3 => {
            let v = u32::from_str_radix(h, 16).ok()?;
            let (r, g, b) = ((v >> 8) & 0xf, (v >> 4) & 0xf, v & 0xf);
            Some(((r * 17) << 16) | ((g * 17) << 8) | (b * 17))
        }
        _ => None,
    }
}

/// Case-insensitive glob with `*` and `?`. A pattern without wildcards matches as a substring.
pub fn glob(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.trim().to_lowercase().chars().collect();
    if p.is_empty() {
        return false;
    }
    let t: Vec<char> = text.to_lowercase().chars().collect();
    if !p.iter().any(|&c| c == '*' || c == '?') {
        let ps: String = p.iter().collect();
        return text.to_lowercase().contains(&ps);
    }
    let (mut pi, mut ti, mut star, mut mark) = (0, 0, None, 0);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_class_tags_from_names() {
        assert_eq!(strip_name_class("(P) Max Power"), "Max Power");
        assert_eq!(strip_name_class("(PA)Max  Power"), "Max Power");
        assert_eq!(strip_name_class("Max Power (Am)"), "Max Power");
        assert_eq!(strip_name_class("Max Power"), "Max Power");
        assert_eq!(strip_name_class("(P)"), "(P)");
    }
    use crate::config::{ClassRules, DriverOverride};

    #[test]
    fn globbing() {
        assert!(glob("porsche*", "Porsche 911 GT3 R"));
        assert!(glob("*gt3*", "BMW M4 GT3"));
        assert!(glob("gt3", "BMW M4 GT3"));
        assert!(!glob("gt4*", "BMW M4 GT3"));
        assert!(glob("car ?", "Car 7"));
    }

    #[test]
    fn each_driver_has_a_main_and_a_secondary_class() {
        let class = |id: &str, name: &str, color: &str, numbers: &[&str]| LeagueClass {
            id: id.into(),
            name: name.into(),
            color: color.into(),
            rules: ClassRules { car_numbers: numbers.iter().map(|n| n.to_string()).collect(), ..Default::default() },
            ..Default::default()
        };
        let league = League {
            classes: vec![class("pro", "Pro", "#ff0000", &["1"]), class("am", "Am", "#0000ff", &[]), class("rookie", "Rookie Cup", "#00ff00", &[])],
            driver_overrides: vec![
                // Main class from the rules (Pro), secondary picked.
                DriverOverride { customer_id: 7, class2_id: "rookie".into(), ..Default::default() },
                // Both picked, from any of the classes.
                DriverOverride { customer_id: 8, class_id: "am".into(), class2_id: "pro".into(), ..Default::default() },
            ],
            ..Default::default()
        };
        let r = Resolver::new(Some(league));
        let d = |id: i64| Driver { user_id: id, car_number: "1".into(), class_id: 3, ..Default::default() };
        assert_eq!(r.class_of(&d(7)).name, "Pro");
        assert_eq!(r.secondary_of(&d(7)).map(|c| (c.name, c.color)), Some(("Rookie Cup".into(), 0x00ff00)));
        assert_eq!(r.class_of(&d(8)).name, "Am");
        assert_eq!(r.secondary_of(&d(8)).map(|c| c.name), Some("Pro".into()));
        assert!(r.secondary_of(&d(9)).is_none());
    }

    #[test]
    fn old_secondary_classes_keep_working() {
        // A league from before 1.5.3: Rookie Cup was a secondary class, its rules unused.
        let league = League {
            classes: vec![
                LeagueClass {
                    id: "rookie".into(),
                    name: "Rookie Cup".into(),
                    role: "secondary".into(),
                    rules: ClassRules { car_numbers: vec!["1".into()], ..Default::default() },
                    ..Default::default()
                },
                LeagueClass {
                    id: "pro".into(),
                    name: "Pro".into(),
                    rules: ClassRules { car_numbers: vec!["1".into()], ..Default::default() },
                    ..Default::default()
                },
            ],
            driver_overrides: vec![
                DriverOverride { customer_id: 7, class2_id: "rookie".into(), ..Default::default() },
                // Picked as a main class by mistake, which was never used.
                DriverOverride { customer_id: 8, class_id: "rookie".into(), ..Default::default() },
            ],
            ..Default::default()
        };
        let r = Resolver::new(Some(league));
        let d = |id: i64| Driver { user_id: id, car_number: "1".into(), class_id: 3, ..Default::default() };
        assert_eq!(r.class_of(&d(7)).name, "Pro");
        assert_eq!(r.secondary_of(&d(7)).map(|c| c.name), Some("Rookie Cup".into()));
        assert_eq!(r.class_of(&d(8)).name, "Pro");
        let l = r.league().unwrap();
        assert!(l.classes.iter().all(|c| c.role.is_empty()));
    }

    #[test]
    fn classes_by_iracing_class_name_name_tag_or_none() {
        let class = |id: &str, name: &str, ir: &[&str]| LeagueClass {
            id: id.into(),
            name: name.into(),
            color: "#fff".into(),
            rules: ClassRules { iracing_class_names: ir.iter().map(|s| s.to_string()).collect(), ..Default::default() },
            ..Default::default()
        };
        let league = League {
            classes: vec![class("gt3", "GT3", &["GT3*"]), class("pro", "Pro", &[]), class("pa", "Pro-Am", &[]), class("am", "Am", &[])],
            driver_overrides: vec![
                DriverOverride { customer_id: 9, class_id: NO_CLASS.into(), ..Default::default() },
                DriverOverride { customer_id: 10, class_id: NO_CLASS.into(), class2_id: "am".into(), ..Default::default() },
            ],
            ..Default::default()
        };
        let r = Resolver::new(Some(league.clone()));
        let d = |id: i64, name: &str, class: &str| Driver { user_id: id, name: name.into(), class_name: class.into(), ..Default::default() };
        assert_eq!(r.class_of(&d(1, "Max", "GT3 Class")).id, "lggt3");
        // Name tags: the class's initials, or its name.
        assert_eq!(r.class_of(&d(2, "(P) Dave Price", "GT3 Class")).id, "lgpro");
        assert_eq!(r.class_of(&d(3, "(PA) Mat Gatter", "")).id, "lgpa");
        assert_eq!(r.class_of(&d(4, "Jo Am (AM)", "")).id, "lgam");
        assert_eq!(r.class_of(&d(5, "(Pro-Am) Jo", "")).id, "lgpa");
        // "—" on the roster: no class; with no 2nd class either, off the overlays.
        assert_eq!(r.class_of(&d(9, "(P) Safety Car", "GT3 Class")).id, "none");
        assert!(r.display(&d(9, "Safety Car", "")).2);
        assert!(!r.display(&d(10, "Rookie", "")).2);
        let shown = Resolver::new(Some(League { show_unclassed: true, ..league }));
        assert!(!shown.display(&d(9, "Safety Car", "")).2);
    }

    #[test]
    fn league_classes_override_iracing() {
        let league = League {
            id: "l".into(),
            name: "Endurance".into(),
            classes: vec![
                LeagueClass {
                    id: "pro".into(),
                    name: "Pro".into(),
                    color: "#f00".into(),
                    rules: ClassRules { car_numbers: vec!["1".into()], ..Default::default() },
                    ..Default::default()
                },
                LeagueClass {
                    id: "am".into(),
                    name: "Am".into(),
                    color: "#00ff00".into(),
                    rules: ClassRules { team_names: vec!["*amateur*".into()], ..Default::default() },
                    ..Default::default()
                },
            ],
            driver_overrides: vec![DriverOverride { customer_id: 42, display_name: "Ace".into(), ..Default::default() }],
            fallback: "other".into(),
            ..Default::default()
        };
        let r = Resolver::new(Some(league));
        let d = |num: &str, team: &str| Driver { car_number: num.into(), team_name: team.into(), class_id: 7, ..Default::default() };
        assert_eq!(r.class_of(&d("1", "x")).name, "Pro");
        assert_eq!(r.class_of(&d("1", "x")).color, 0xff0000);
        assert_eq!(r.class_of(&d("5", "Amateur Hour")).name, "Am");
        assert_eq!(r.class_of(&d("5", "x")).id, "other");
        let me = Driver { user_id: 42, name: "Real".into(), ..Default::default() };
        assert_eq!(r.display(&me).0, "Ace");
        assert_eq!(Resolver::default().class_of(&d("1", "x")).id, "ir7");
    }
}
