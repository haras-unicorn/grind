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

fn solve1(_input: &str) -> anyhow::Result<usize> {
  Ok(0)
}

fn solve2(_input: &str) -> anyhow::Result<usize> {
  Ok(0)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    assert_eq!(solve1("").unwrap(), 0);
  }

  #[test]
  fn solves_example2() {
    assert_eq!(solve2("").unwrap(), 0);
  }
}
