use airbnb::*;
use std::collections::BTreeMap;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).map(String::as_str).unwrap_or("bookings.ics");
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("read {path}: {e}");
            return;
        }
    };
    let evs = parse(&text);
    println!("{path}: {} events", evs.len());
    let mut by_month: BTreeMap<String, usize> = BTreeMap::new();
    for e in &evs {
        let m = if e.dtstart.len() >= 6 {
            e.dtstart[0..6].to_string()
        } else {
            "?".into()
        };
        *by_month.entry(m).or_default() += 1;
        println!(
            "  {} {} — {} → {}",
            e.dtstart, e.summary, e.location, e.dtend
        );
    }
    println!("by month:");
    for (m, n) in by_month {
        println!("  {m}: {n}");
    }
}
