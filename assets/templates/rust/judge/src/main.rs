//! Reads the input from stdin and prints the answer to stdout.
//!
//! It uses only the standard library, so a judge can compile it as it is.

use std::error::Error;
use std::io::Read;

#[allow(
  clippy::print_stdout,
  reason = "the answer of the problem goes to stdout"
)]
fn main() -> Result<(), Box<dyn Error>> {
  let mut input = String::new();
  std::io::stdin().read_to_string(&mut input)?;

  println!("{}", solve(&input)?);

  Ok(())
}

fn solve(input: &str) -> Result<i64, Box<dyn Error>> {
  let mut sum = 0_i64;
  for word in input.split_whitespace() {
    let number: i64 = word.parse()?;
    sum = sum.checked_add(number).ok_or("Overflow")?;
  }
  Ok(sum)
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
