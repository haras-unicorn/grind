//! Reads the input from stdin and prints the answer to stdout.

use std::io::Read;

type Count = usize;
const INITIAL: Count = 0;

type Color = char;
const ILLEGIBLE: Color = '?';

type Barcode<'a> = &'a str;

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

fn solve1(input: &str) -> anyhow::Result<Count> {
  input
    .split_whitespace()
    .try_fold(INITIAL, |count, barcode| {
      Ok(count.saturating_add(instruction_count(barcode)?))
    })
}

fn solve2(input: &str) -> anyhow::Result<Count> {
  instruction_count(&input.split_whitespace().collect::<String>())
}

fn instruction_count(input: Barcode) -> anyhow::Result<Count> {
  let original = input.chars().collect::<Vec<_>>();

  for count in 1..original.len() {
    let mut correct = true;
    let mut chars = original.iter().take(count).cloned().collect::<Vec<_>>();
    for (index, &char) in original.iter().enumerate() {
      if char == ILLEGIBLE {
        continue;
      }

      let in_sequence_index = index.strict_rem(count);
      let in_sequence_char =
        chars.get_mut(in_sequence_index).ok_or_else(|| {
          anyhow::anyhow!(
            "Reading in-sequence index {in_sequence_index} failed."
          )
        })?;

      if *in_sequence_char == ILLEGIBLE {
        *in_sequence_char = char;
        continue;
      }

      if *in_sequence_char != char {
        correct = false;
        break;
      }
    }

    if correct {
      return Ok(count);
    }
  }

  Ok(original.len())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    // spellchecker:disable-next-line
    assert_eq!(solve1("rgbrgbrgbr").unwrap(), 3);
    assert_eq!(solve1("?rv").unwrap(), 2);
    assert_eq!(solve1("o??v???y").unwrap(), 5);
    assert_eq!(solve1("??bg?v??").unwrap(), 4);
    assert_eq!(solve1("??bg?g??").unwrap(), 2);
    assert_eq!(solve1("??b?????").unwrap(), 1);
    assert_eq!(solve1("???bgg??g").unwrap(), 3);
  }

  #[test]
  fn solves_example2() {
    assert_eq!(
      solve2(
        r#"
          rro??
          ?g
          ?g???
          ??r?????
          ??g?
          ??
          yy?v?o
          ???v
          b?g??
          ?y??v?or
          ????r?o
          ??
          ?????
          ?r??v?r
        "#
      )
      .unwrap(),
      16
    );
  }
}
