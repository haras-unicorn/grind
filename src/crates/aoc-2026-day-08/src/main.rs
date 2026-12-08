//! Reads the input from stdin and prints the answers of both parts to stdout.

use std::{io::Read, ops::Range};

use anyhow::Context as _;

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

fn solve1(input: &str) -> anyhow::Result<String> {
  let parsed = parse(input)?;
  let password = create_password_naive(&parsed)?;
  Ok(password)
}

fn solve2(input: &str) -> anyhow::Result<String> {
  let mut parsed = parse(input)?;
  parsed.start = parsed.start.saturating_add(100000000000000);
  let password = create_password(&parsed)?;
  Ok(password)
}

#[allow(dead_code, reason = "Useful for testing.")]
fn solve(input: &str) -> anyhow::Result<String> {
  let parsed = parse(input)?;
  let password = create_password(&parsed)?;
  Ok(password)
}

fn create_password(input: &Parsed) -> anyhow::Result<String> {
  // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
  // {
  //   dbg!(input.seed, input.start, input.length);
  // }

  let mut indices = vec![input.seed.len(); input.length];
  let start_index = input.start.saturating_sub(1);
  let end_index = input.start.saturating_add(input.length.saturating_sub(1));

  // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
  // {
  //   dbg!(start_index, end_index);
  // }

  let (end_step, end_length) = {
    let mut step = 1;
    let mut length = input.seed.len();
    while length <= end_index {
      length = length.saturating_add(step);
      step = step.saturating_add(1);
    }
    (step.saturating_sub(1), length)
  };

  // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
  // {
  //   dbg!(end_step, end_length);
  // }

  for (password_index, mut seed_index) in (start_index..end_index).enumerate() {
    // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
    // {
    //   dbg!(password_index, seed_index);
    // }
    let mut step = end_step;
    let mut length = end_length;
    while step > 0 {
      let next_length = length.saturating_sub(step);
      let next_step = step.saturating_sub(1);
      if seed_index >= next_length && seed_index < length {
        let index_in_addition = seed_index.saturating_sub(next_length);
        let addition_length = length.saturating_sub(next_length);
        let index_in_extraction = addition_length
          .saturating_sub(index_in_addition)
          .saturating_sub(1);
        seed_index = next_step.saturating_add(index_in_extraction);
        // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
        // {
        //   dbg!(
        //     step,
        //     length,
        //     index_in_addition,
        //     addition_length,
        //     index_in_extraction,
        //     extracted_start,
        //     seed_index
        //   );
        // }
      }
      length = next_length;
      step = next_step;
    }
    // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
    // {
    //   dbg!(password_index, seed_index);
    // }
    *indices
      .get_mut(password_index)
      .with_context(|| anyhow::anyhow!("{password_index} out of bounds."))? =
      seed_index;
  }

  let mut password = String::new();
  for index in indices {
    password.push_str(
      input
        .seed
        .get(index..index.saturating_add(1))
        .with_context(|| {
          anyhow::anyhow!("{index} not found in {}", input.seed)
        })?,
    );
  }

  Ok(password)
}

fn create_password_naive(input: &Parsed) -> anyhow::Result<String> {
  let mut password = input.seed.to_string();

  let end = input.start.saturating_add(input.length);
  let mut step: usize = 1;
  while password.len() < end {
    let range = step_range(step);
    password.push_str(
      &password
        .get(range.clone())
        .with_context(|| anyhow::anyhow!("{range:?} not found in {password}"))?
        .chars()
        .rev()
        .collect::<String>(),
    );
    // #[allow(clippy::print_stderr, reason = "Temporary debug.")]
    // {
    //   eprintln!("{step}: {password}");
    // }
    step = step.saturating_add(1);
  }
  let start = input.start.saturating_sub(1);
  let end = input.start.saturating_add(input.length.saturating_sub(1));
  let range = start..end;

  Ok(
    password
      .get(range.clone())
      .with_context(|| anyhow::anyhow!("{range:?} not found in {password}"))?
      .to_string(),
  )
}

fn step_range(step: usize) -> Range<usize> {
  let start = step.saturating_sub(1);
  let end = start.saturating_add(step);
  start..end
}

struct Parsed<'a> {
  seed: &'a str,
  start: usize,
  length: usize,
}

fn parse<'a>(input: &'a str) -> anyhow::Result<Parsed<'a>> {
  let mut lines = input.trim().lines();

  let seed = lines
    .next()
    .ok_or_else(|| anyhow::anyhow!("{input} doesn't contain the seed."))?
    .trim()
    .split(' ')
    .nth(1)
    .ok_or_else(|| anyhow::anyhow!("{input} doesn't contain the seed."))?;

  let start = lines
    .next()
    .ok_or_else(|| anyhow::anyhow!("{input} doesn't contain the start."))?
    .trim()
    .split(' ')
    .nth(2)
    .ok_or_else(|| anyhow::anyhow!("{input} doesn't contain the start."))?
    .parse::<usize>()
    .with_context(|| anyhow::anyhow!("{input} doesn't contain the start."))?;

  let length = lines
    .next()
    .ok_or_else(|| anyhow::anyhow!("{input} doesn't contain the length."))?
    .trim()
    .split(' ')
    .nth(2)
    .ok_or_else(|| anyhow::anyhow!("{input} doesn't contain the length."))?
    .parse::<usize>()
    .with_context(|| anyhow::anyhow!("{input} doesn't contain the length."))?;

  Ok(Parsed {
    seed,
    start,
    length,
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    assert_eq!(
      solve1(
        r#"
          Seed: abcde
          Password start: 60
          Password length: 8
        "#
      )
      .unwrap(),
      // spell-checker: disable-next-line
      "dceacbed"
    );
    assert_eq!(
      solve(
        r#"
          Seed: abcde
          Password start: 60
          Password length: 8
        "#
      )
      .unwrap(),
      // spell-checker: disable-next-line
      "dceacbed"
    );
  }

  #[test]
  fn solves_example2() {
    assert_eq!(
      solve2(
        r#"
          Seed: abcde
          Password start: 60
          Password length: 8
        "#
      )
      .unwrap(),
      // spell-checker: disable-next-line
      "edebcaac"
    );
  }
}
