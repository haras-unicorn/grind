//! Reads the input from stdin and prints the answer to stdout.

use std::io::Read;

#[allow(
  clippy::print_stdout,
  reason = "the answer of the problem goes to stdout"
)]
fn main() -> anyhow::Result<()> {
  let mut input = String::new();
  std::io::stdin().read_to_string(&mut input)?;

  let answer = solve(&input)?;
  println!("{answer}");

  Ok(())
}

fn solve(input: &str) -> anyhow::Result<i64> {
  input
    .split_whitespace()
    .map(parse_number)
    .try_fold(0_i64, |sum, number| {
      sum
        .checked_add(number?)
        .ok_or_else(|| anyhow::anyhow!("Overflow"))
    })
}

fn parse_number(word: &str) -> anyhow::Result<i64> {
  Ok(word.parse()?)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sums_the_numbers() {
    assert_eq!(solve("1 2\n3\n").unwrap(), 6);
  }

  #[test]
  fn rejects_a_word_that_is_not_a_number() {
    assert!(solve("one").is_err());
  }

  #[test]
  fn reports_an_overflow() {
    let input = format!("{} 1", i64::MAX);
    assert!(solve(&input).is_err());
  }
}
