//! Durations on the command line: `90s`, `25m`, `1h30m`.

use std::time::Duration;

const LONGEST: Duration = Duration::from_secs(24 * 60 * 60);

/// Reads whole numbers with a unit, the larger units first.
pub fn parse(text: &str) -> Result<Duration, String> {
  let invalid = || format!("{text:?} is not a duration such as 90s, 25m or 1h30m");
  let mut rest = text;
  let mut seconds: u64 = 0;
  for (unit, length) in [('h', 3600), ('m', 60), ('s', 1)] {
    if let Some((number, tail)) = rest.split_once(unit) {
      let count: u64 = number.parse().map_err(|_| invalid())?;
      seconds = count
        .checked_mul(length)
        .and_then(|part| seconds.checked_add(part))
        .ok_or_else(invalid)?;
      rest = tail;
    }
  }
  if !rest.is_empty() || seconds == 0 {
    return Err(invalid());
  }
  let duration = Duration::from_secs(seconds);
  if duration > LONGEST {
    return Err("the longest duration is 24h".to_owned());
  }
  Ok(duration)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn units_add_up() {
    for (text, seconds) in [("90s", 90), ("25m", 1500), ("1h30m", 5400), ("24h", 86400)] {
      assert_eq!(parse(text), Ok(Duration::from_secs(seconds)), "{text}");
    }
  }

  #[test]
  fn anything_else_is_refused() {
    for text in [
      "",
      "5",
      "0m",
      "m",
      "-5m",
      "1.5h",
      "30m1h",
      "5m ",
      "25h",
      "99999999999999999999h",
    ] {
      assert!(parse(text).is_err(), "{text:?}");
    }
  }
}
