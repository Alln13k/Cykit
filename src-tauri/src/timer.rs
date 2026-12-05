/// Returns the notification thresholds crossed between two elapsed times.
/// The interval is open on the left so a restored session does not repeat alerts.
pub fn crossed(previous: u64, current: u64, duration: u64) -> Vec<&'static str> {
    let mut result = Vec::new();
    for (name, threshold) in [
        ("half", Some(duration.div_ceil(2))),
        ("15", duration.checked_sub(900)),
        ("5", duration.checked_sub(300)),
        ("30", duration.checked_sub(30)),
    ] {
        if let Some(at) = threshold {
            if at > previous && at <= current {
                result.push(name);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::crossed;

    #[test]
    fn thresholds_do_not_repeat_when_resuming() {
        assert_eq!(crossed(29, 30, 60), vec!["half", "30"]);
        assert!(crossed(30, 31, 60).is_empty());
    }

    #[test]
    fn short_durations_skip_unreachable_thresholds() {
        assert_eq!(crossed(0, 61, 60), vec!["half", "30"]);
    }
}
