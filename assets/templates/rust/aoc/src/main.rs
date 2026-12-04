//! Reads the input from stdin and prints the answers of both parts to stdout.

use std::io::Read;

#[allow(
  clippy::print_stdout,
  reason = "the answer of the problem goes to stdout"
)]
fn main() -> anyhow::Result<()> {
  let mut input = String::new();
  std::io::stdin().read_to_string(&mut input)?;

  let answer1 = solve1(&input)?;
  let answer2 = solve2(&input)?;
  println!("{answer1} {answer2}");

  Ok(())
}

fn solve1(input: &str) -> anyhow::Result<i64> {
  input
    .split_whitespace()
    .map(parse_number)
    .try_fold(0_i64, |sum, number| {
      sum
        .checked_add(number?)
        .ok_or_else(|| anyhow::anyhow!("Overflow"))
    })
}

fn solve2(input: &str) -> anyhow::Result<usize> {
  Ok(input.split_whitespace().count())
}

fn parse_number(word: &str) -> anyhow::Result<i64> {
  Ok(word.parse()?)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    assert_eq!(solve1("1 2\n3\n").unwrap(), 6);
  }

  #[test]
  fn solves_example2() {
    assert_eq!(solve2("1 2\n3\n").unwrap(), 3);
  }
}
