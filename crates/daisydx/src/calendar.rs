use dioxus::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Date {
    year: u16,
    month: u8,
    day: u8,
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    fn parse(value: &str) -> Option<Self> {
        if value.len() != 10 || !value.is_ascii() || &value[4..5] != "-" || &value[7..8] != "-" {
            return None;
        }
        if !value
            .bytes()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
        {
            return None;
        }
        let date = Self {
            year: value[..4].parse().ok()?,
            month: value[5..7].parse().ok()?,
            day: value[8..].parse().ok()?,
        };
        (date.year > 0
            && (1..=12).contains(&date.month)
            && (1..=days_in_month(date.year, date.month)).contains(&date.day))
        .then_some(date)
    }
    fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
    fn month_key(self) -> String {
        format!("{:04}-{:02}", self.year, self.month)
    }
    fn first(self) -> Self {
        Self { day: 1, ..self }
    }
    fn weekday(self) -> usize {
        let year = self.year as usize - 1;
        let before_year = 365 * year + year / 4 - year / 100 + year / 400;
        let before_month: usize = (1..self.month)
            .map(|month| days_in_month(self.year, month) as usize)
            .sum();
        (before_year + before_month + self.day as usize) % 7
    }
    fn shift_month(self, delta: i32) -> Option<Self> {
        let index = (self.year as i32 - 1) * 12 + self.month as i32 - 1 + delta;
        if !(0..9999 * 12).contains(&index) {
            return None;
        }
        let year = (index / 12 + 1) as u16;
        let month = (index % 12 + 1) as u8;
        Some(Self {
            year,
            month,
            day: self.day.min(days_in_month(year, month)),
        })
    }
    fn shift_days(mut self, delta: i32) -> Option<Self> {
        for _ in 0..delta.unsigned_abs() {
            if delta > 0 {
                if self.day < days_in_month(self.year, self.month) {
                    self.day += 1;
                } else {
                    self = self.shift_month(1)?.first();
                }
            } else if self.day > 1 {
                self.day -= 1;
            } else {
                self = self.shift_month(-1)?;
                self.day = days_in_month(self.year, self.month);
            }
        }
        Some(self)
    }
}

fn allowed(date: Date, min: Option<Date>, max: Option<Date>) -> bool {
    min.is_none_or(|min| date >= min) && max.is_none_or(|max| date <= max)
}

fn keyboard_date(date: Date, key: &Key) -> Option<Date> {
    match key {
        Key::ArrowRight => date.shift_days(1),
        Key::ArrowLeft => date.shift_days(-1),
        Key::ArrowDown => date.shift_days(7),
        Key::ArrowUp => date.shift_days(-7),
        Key::Home => date.shift_days(-(date.weekday() as i32)),
        Key::End => date.shift_days(6 - date.weekday() as i32),
        Key::PageUp => date.shift_month(-1),
        Key::PageDown => date.shift_month(1),
        _ => None,
    }
}

/// Controlled Gregorian calendar props. No external calendar script is required.
#[derive(Props, Clone, PartialEq)]
pub struct CalendarProps {
    /// Stable document-unique ID prefix.
    pub id: String,
    /// Visible month, ISO YYYY-MM. Invalid input falls back to the selected month,
    /// minimum date, then January 2000.
    pub month: String,
    /// Optional selected ISO date, YYYY-MM-DD.
    pub value: Option<String>,
    /// Inclusive minimum ISO date; invalid bounds are ignored.
    pub min: Option<String>,
    /// Inclusive maximum ISO date; invalid bounds are ignored.
    pub max: Option<String>,
    /// Called with the requested visible month after navigation.
    pub onmonthchange: EventHandler<String>,
    /// Called with a selected ISO date. Parent owns value.
    pub onselect: EventHandler<String>,
    /// Accessible calendar name; month and year are appended.
    #[props(default = "Choose a date".into())]
    pub label: String,
    /// Disable navigation and selection.
    #[props(default)]
    pub disabled: bool,
    /// Additional wrapper classes.
    #[props(default)]
    pub class: String,
}

/// Rust-owned day grid with native buttons and APG-style keyboard navigation.
/// Labels are English and weeks start Sunday. WebView features enable focus
/// movement; native pointer selection and rendering do not require an adapter.
pub fn Calendar(props: CalendarProps) -> Element {
    let selected = props.value.as_deref().and_then(Date::parse);
    let min = props.min.as_deref().and_then(Date::parse);
    let max = props.max.as_deref().and_then(Date::parse);
    let base = Date::parse(&format!("{}-01", props.month))
        .or(selected)
        .or(min)
        .unwrap_or(Date {
            year: 2000,
            month: 1,
            day: 1,
        })
        .first();
    let mut focused = use_signal(|| None::<Date>);
    #[cfg(feature = "webview")]
    {
        let id = props.id.clone();
        use_effect(use_reactive((&props.month,), move |(month,)| {
            if let Some(date) = focused()
                && date.month_key() == month
            {
                crate::platform::focus(format!("{id}-{}", date.iso()));
            }
        }));
    }
    let active = focused()
        .filter(|date| date.first() == base && allowed(*date, min, max))
        .or(selected.filter(|date| date.first() == base && allowed(*date, min, max)))
        .or_else(|| {
            (1..=days_in_month(base.year, base.month))
                .map(|day| Date { day, ..base })
                .find(|date| allowed(*date, min, max))
        });
    let previous = base
        .shift_month(-1)
        .filter(|date| min.is_none_or(|min| date.first() >= min.first()));
    let next = base
        .shift_month(1)
        .filter(|date| max.is_none_or(|max| date.first() <= max.first()));
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let heading = format!("{} {}", months[base.month as usize - 1], base.year);
    let offset = base.weekday();
    let count = days_in_month(base.year, base.month) as usize;
    let weeks = (offset + count).div_ceil(7);
    rsx! { div { class: "inline-block w-72 max-w-full rounded-box border border-base-300 bg-base-100 p-2 {props.class}",
        div { class: "flex items-center justify-between gap-3",
            button { class: "btn btn-ghost btn-sm", r#type: "button", "aria-label": "Previous month",
                disabled: props.disabled || previous.is_none(),
                onclick: move |_| { if let Some(date) = previous { focused.set(None); props.onmonthchange.call(date.month_key()); } }, "‹" }
            h3 { id: "{props.id}-heading", class: "m-0 text-base", "{heading}" }
            button { class: "btn btn-ghost btn-sm", r#type: "button", "aria-label": "Next month",
                disabled: props.disabled || next.is_none(),
                onclick: move |_| { if let Some(date) = next { focused.set(None); props.onmonthchange.call(date.month_key()); } }, "›" }
        }
        table { class: "table table-xs table-fixed w-full", role: "grid", "aria-label": "{props.label}: {heading}",
            thead { tr { for name in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] { th { scope: "col", class: "px-0 text-center", "{name}" } } } }
            tbody {
                for week in 0..weeks {
                    tr { key: "{week}",
                        for column in 0..7 {
                            if let Some(day) = (week * 7 + column).checked_sub(offset).filter(|index| *index < count) {
                                {
                                    let date = Date { day: day as u8 + 1, ..base };
                                    let iso = date.iso();
                                    rsx! { td { key: "{column}", class: "p-0", "aria-selected": (selected == Some(date)).to_string(),
                                        button { id: "{props.id}-{iso}", r#type: "button",
                                            class: if selected == Some(date) { "btn btn-primary btn-sm w-full min-w-0 p-0" } else { "btn btn-ghost btn-sm w-full min-w-0 p-0" },
                                            "aria-label": iso, disabled: props.disabled || !allowed(date, min, max),
                                            tabindex: if active == Some(date) { 0 } else { -1 },
                                            onclick: move |_| { focused.set(Some(date)); props.onselect.call(date.iso()); },
                                            onfocus: move |_| { if focused() != Some(date) { focused.set(Some(date)); } },
                                            onkeydown: move |event| {
                                                if let Some(target) = keyboard_date(date, &event.key()) {
                                                    event.prevent_default();
                                                    if !props.disabled && allowed(target, min, max) {
                                                        focused.set(Some(target));
                                                        if target.first() != base { props.onmonthchange.call(target.month_key()); }
                                                    }
                                                }
                                            },
                                            "{date.day}"
                                        }
                                    } }
                                }
                            } else { td { key: "{column}", "aria-hidden": "true" } }
                        }
                    }
                }
            }
        }
    } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_validate_and_respect_gregorian_centuries() {
        for value in [
            "0000-01-01",
            "2026-02-29",
            "1900-02-29",
            "2026-13-01",
            "２０２６-01-01",
            "2026-1-01",
            "+026-01-01",
        ] {
            assert!(Date::parse(value).is_none(), "{value}");
        }
        for value in ["0001-01-01", "2000-02-29", "2024-02-29", "9999-12-31"] {
            assert_eq!(Date::parse(value).unwrap().iso(), value);
        }
        assert_eq!(Date::parse("2026-01-01").unwrap().weekday(), 4);
        assert_eq!(Date::parse("0001-01-01").unwrap().weekday(), 1);
    }
    #[test]
    fn navigation_crosses_months_and_clamps_leap_dates() {
        let date = Date::parse("2024-03-31").unwrap();
        assert_eq!(date.shift_month(-1).unwrap().iso(), "2024-02-29");
        assert_eq!(
            Date::parse("2026-01-01")
                .unwrap()
                .shift_days(-1)
                .unwrap()
                .iso(),
            "2025-12-31"
        );
        assert_eq!(Date::parse("9999-12-31").unwrap().shift_days(1), None);
        assert_eq!(Date::parse("0001-01-01").unwrap().shift_days(-1), None);
        assert_eq!(keyboard_date(date, &Key::Home).unwrap().iso(), "2024-03-31");
        assert_eq!(keyboard_date(date, &Key::End).unwrap().iso(), "2024-04-06");
    }
    #[test]
    fn date_bounds_are_inclusive_and_reversed_bounds_disable_all_dates() {
        let min = Date::parse("2026-01-10");
        let max = Date::parse("2026-01-12");
        assert!(allowed(min.unwrap(), min, max));
        assert!(allowed(max.unwrap(), min, max));
        assert!(!allowed(Date::parse("2026-01-09").unwrap(), min, max));
        assert!(!allowed(min.unwrap(), max, min));
    }
}
