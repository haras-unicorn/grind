//! Reads the input from stdin and prints the answer to stdout.

use std::{collections::HashMap, io::Read};

type Id = usize;
type Count = usize;
type Product = usize;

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

fn solve1(input: &str) -> anyhow::Result<Product> {
  let mut counts = input
    .split_whitespace()
    .try_fold(
      &mut HashMap::new(),
      |counts, id| -> anyhow::Result<&mut HashMap<Id, Count>> {
        let id = id.parse::<Id>()?;
        if let Some(count) = counts.get_mut(&id) {
          *count = count.saturating_add(1);
        } else {
          counts.insert(id, 1);
        }
        Ok(counts)
      },
    )?
    .iter_mut()
    .map(|(id, count)| (*id, *count))
    .collect::<Vec<(Id, Id)>>();
  counts.sort_by_key(|(_, count)| *count);
  Ok(
    counts
      .iter()
      .rev()
      .take(3)
      .fold(1, |product, (id, _)| product.saturating_mul(*id)),
  )
}

fn solve2(input: &str) -> anyhow::Result<Product> {
  let mut counts = input
    .split_whitespace()
    .try_fold(
      &mut HashMap::new(),
      |counts, id| -> anyhow::Result<&mut HashMap<Id, Count>> {
        let id = id.parse::<Id>()?;
        if let Some(count) = counts.get_mut(&id) {
          *count = count.saturating_add(1);
        } else {
          counts.insert(id, 1);
        }
        Ok(counts)
      },
    )?
    .iter_mut()
    .map(|(id, count)| (*id, *count))
    .collect::<Vec<(Id, Id)>>();
  counts.sort_by_key(|(_, count)| *count);
  Ok(
    counts
      .iter()
      .take(3)
      .fold(1, |product, (id, _)| product.saturating_mul(*id)),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    assert_eq!(
      solve1(
        r#"
      57
      57
      55
      57
      76
      78
      57
      45
      43
      78
      43
      76
      43
      78
      57
      45
      57
      76
      43
      43
      76
    "#
      )
      .unwrap(),
      186276
    );
  }

  #[test]
  fn solves_example2() {
    assert_eq!(
      solve2(
        r#"
      57
      57
      55
      57
      76
      78
      57
      45
      43
      78
      43
      76
      43
      78
      57
      45
      57
      76
      43
      43
      76
    "#
      )
      .unwrap(),
      193050
    );
  }
}
