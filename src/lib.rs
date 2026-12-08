//! SigmaOS-airbnb — iCalendar (RFC 5545) parser for booking/lodging
//! data interchange. Handles folded lines, escaped chars, DTSTART/
//! DTEND/DTSTAMP/SUMMARY/LOCATION/UID/RRULE basics.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct CalEvent {
    pub uid: String,
    pub summary: String,
    pub location: String,
    pub dtstart: String,
    pub dtend: String,
    pub dtstamp: String,
    pub rrule: Option<String>,
    pub props: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CalComponent {
    Event(CalEvent),
    Todo,
    Journal,
    Other(String),
    VCalendar,
}

/// Unfold RFC 5545 content lines (continuation = leading space/tab).
pub fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in text.lines() {
        if (raw.starts_with(' ') || raw.starts_with('\t')) && !out.is_empty() {
            out.last_mut().unwrap().push_str(raw[1..].trim_end());
        } else {
            out.push(raw.trim_end().to_string());
        }
    }
    out
}

/// Unescape TEXT values per RFC 5545.
pub fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
        .replace("\\N", "\n")
        .replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\\\", "\\")
}

/// A parsed content line: name, params, value.
pub type PropLine = (String, Vec<(String, String)>, String);

/// Split "NAME;PARAM=VAL;PARAM2=VAL2:value".
pub fn split_prop(line: &str) -> Option<PropLine> {
    let (head, value) = line.split_once(':')?;
    let mut parts = head.split(';');
    let name = parts.next()?.to_string();
    let mut params = Vec::new();
    for p in parts {
        if let Some((k, v)) = p.split_once('=') {
            params.push((k.to_string(), v.to_string()));
        }
    }
    Some((name, params, value.to_string()))
}

/// Parse a VCALENDAR into events.
pub fn parse(text: &str) -> Vec<CalEvent> {
    let lines = unfold(text);
    let mut events = Vec::new();
    let mut cur: Option<CalEvent> = None;
    let mut in_event = false;
    for l in &lines {
        if l == "BEGIN:VEVENT" {
            in_event = true;
            cur = Some(CalEvent {
                uid: String::new(),
                summary: String::new(),
                location: String::new(),
                dtstart: String::new(),
                dtend: String::new(),
                dtstamp: String::new(),
                rrule: None,
                props: BTreeMap::new(),
            });
            continue;
        }
        if l == "END:VEVENT" {
            in_event = false;
            if let Some(e) = cur.take() {
                events.push(e);
            }
            continue;
        }
        if !in_event {
            continue;
        }
        let Some((name, _params, value)) = split_prop(l) else {
            continue;
        };
        let uname = name.to_uppercase();
        if let Some(e) = cur.as_mut() {
            match uname.as_str() {
                "UID" => e.uid = value.clone(),
                "SUMMARY" => e.summary = unescape(&value),
                "LOCATION" => e.location = unescape(&value),
                "DTSTART" => e.dtstart = value.clone(),
                "DTEND" => e.dtend = value.clone(),
                "DTSTAMP" => e.dtstamp = value.clone(),
                "RRULE" => e.rrule = Some(value.clone()),
                _ => {
                    e.props.insert(uname, value.clone());
                }
            }
        }
    }
    events
}

/// Convert iCal date "YYYYMMDD" or "YYYYMMDDTHHMMSS" to display form.
pub fn fmt_date(d: &str) -> String {
    if d.len() >= 8 {
        format!(
            "{}-{}-{}{}",
            &d[0..4],
            &d[4..6],
            &d[6..8],
            if d.len() > 8 {
                format!(" {}", &d[9..d.len().min(15)])
            } else {
                String::new()
            }
        )
    } else {
        d.to_string()
    }
}

/// Find date overlaps: does event span [qs,qe] (same string format, lexicographic ok for basic)?
pub fn overlaps(e: &CalEvent, qs: &str, qe: &str) -> bool {
    let start = if e.dtstart.is_empty() { "" } else { &e.dtstart };
    let end = if e.dtend.is_empty() { start } else { &e.dtend };
    // inclusive overlap: start <= qe && end >= qs
    start <= qe && end >= qs
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICS: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n\
        BEGIN:VEVENT\r\nUID:abc123\r\nSUMMARY:Beach House\r\n\
        LOCATION:Goa\\, India\r\nDTSTART:20260301T140000Z\r\n\
        DTEND:20260305T110000Z\r\nDTSTAMP:20260201T000000Z\r\nEND:VEVENT\r\n\
        BEGIN:VEVENT\r\nUID:def456\r\nSUMMARY:City Apt\r\n\
        DTSTART;VALUE=DATE:20260410\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn parses_events() {
        let ev = parse(ICS);
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0].uid, "abc123");
        assert_eq!(ev[0].summary, "Beach House");
        assert_eq!(ev[0].location, "Goa, India");
        assert_eq!(ev[0].dtstart, "20260301T140000Z");
    }

    #[test]
    fn unfold_works() {
        let l = unfold("SUMMARY:Long title that \r\n continues here\r\nX:1");
        assert_eq!(l[0], "SUMMARY:Long title that continues here");
    }

    #[test]
    fn overlap() {
        let ev = parse(ICS);
        assert!(overlaps(&ev[0], "20260303", "20260304"));
        assert!(!overlaps(&ev[0], "20260401", "20260402"));
    }
}
