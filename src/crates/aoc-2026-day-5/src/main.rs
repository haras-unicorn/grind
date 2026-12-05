//! Reads the input from stdin and prints the answers of both parts to stdout.

use regex::Regex;
use std::{collections::HashSet, io::Read, sync::LazyLock};

fn sum_possible_instruction_set_results(
  input: &str,
  excessive: bool,
) -> anyhow::Result<Number> {
  let instructions = parse_instructions(input)?;
  let mut possible = HashSet::new();
  possible.insert(ZERO);
  let mut new = true;
  while new {
    new = false;
    for number in possible.iter().cloned().collect::<Vec<_>>() {
      for instruction in &instructions {
        let applied = apply_instruction(number, instruction, excessive)?;
        if possible.insert(applied) {
          new = true;
        }
      }
    }
  }
  Ok(possible.into_iter().sum())
}

fn sum_parsed_instruction_set_results(
  input: &str,
  unique: bool,
  at_most_instructions: Option<Number>,
  excessive: bool,
) -> anyhow::Result<Number> {
  let instructions = parse_instructions(input)?;

  let instruction_set_results = compute_instruction_set_results_with_excess(
    generate_instruction_sets(&instructions, at_most_instructions),
    excessive,
  )?;

  let sum_fn = if unique {
    sum_unique_instruction_set_results
  } else {
    sum_instruction_set_results
  };
  let result_sum = sum_fn(Box::new(
    instruction_set_results.iter().map(|(_, result)| *result),
  ))?;

  // print_instruction_set_results(instruction_set_results.iter(), result_sum);

  Ok(result_sum)
}

fn sum_instruction_set_results<'a>(
  results: impl Iterator<Item = Number> + 'a,
) -> anyhow::Result<Number> {
  let sum = results.sum();
  Ok(sum)
}

fn sum_unique_instruction_set_results<'a>(
  results: impl Iterator<Item = Number> + 'a,
) -> anyhow::Result<Number> {
  let sum = results.collect::<HashSet<_>>().into_iter().sum();
  Ok(sum)
}

#[allow(dead_code, reason = "Leaving it here for future debug")]
#[allow(clippy::print_stderr, reason = "Only for debugging")]
fn print_instruction_set_results<'a>(
  instruction_set_results: impl Iterator<Item = &'a (InstructionSet<'a>, Number)>,
  sum: usize,
) {
  for (instruction_set, result) in instruction_set_results {
    eprintln!("{result}: {}", instruction_set.join(" "));
  }
  eprintln!("{sum}");
}

fn compute_instruction_set_results_with_excess<'a>(
  instruction_sets: impl Iterator<Item = InstructionSet<'a>>,
  excessive: bool,
) -> anyhow::Result<Vec<(InstructionSet<'a>, Number)>> {
  let mut instruction_set_results = Vec::new();
  for instruction_set in instruction_sets {
    instruction_set_results.push((
      instruction_set.clone(),
      apply_instructions(ZERO, &instruction_set, excessive)?,
    ));
  }
  instruction_set_results.sort_by_key(|(_, result)| *result);
  Ok(instruction_set_results)
}

fn generate_instruction_sets<'a>(
  instructions: &'a [Instruction<'a>],
  at_most_instructions: Option<Number>,
) -> Box<dyn Iterator<Item = InstructionSet<'a>> + 'a> {
  let at_most_instructions = std::cmp::min(
    instructions.len(),
    at_most_instructions.unwrap_or(instructions.len()),
  );
  if at_most_instructions.eq(&ZERO) {
    return Box::new(std::iter::empty::<InstructionSet<'a>>());
  }
  if at_most_instructions.eq(&ONE) {
    return Box::new(instructions.iter().map(|instruction| vec![*instruction]));
  }

  Box::new(
    generate_instruction_sets(
      instructions,
      Some(at_most_instructions.saturating_sub(1)),
    )
    .chain(
      generate_instruction_sets(
        instructions,
        Some(at_most_instructions.saturating_sub(1)),
      )
      .flat_map(|set| {
        let set = set.clone();
        instructions.iter().map(move |instruction| {
          set
            .iter()
            .cloned()
            .chain(std::iter::once(*instruction))
            .collect::<Vec<_>>()
        })
      }),
    ),
  )
}

fn apply_instructions(
  number: Number,
  instructions: &InstructionSet,
  excessive: bool,
) -> anyhow::Result<Number> {
  instructions
    .iter()
    .cloned()
    .try_fold(number, |number, instruction| {
      apply_instruction(number, instruction, excessive)
    })
}

fn apply_instruction(
  number: Number,
  instruction: Instruction,
  excessive: bool,
) -> anyhow::Result<Number> {
  let applied = if instruction == CONVERT_FROM_OCTAL_INSTRUCTION {
    convert_from_octal(number)
  } else if instruction == POP_DIGIT_INSTRUCTION {
    pop_digit(number)
  } else if let Ok(digit) = parse_push_digit(instruction) {
    push_digit(number, digit)
  } else if let Ok(digit) = parse_multiply(instruction) {
    multiply_digit(number, digit)
  } else if let Ok(digit) = parse_divide(instruction) {
    divide_digit(number, digit)
  } else if let Ok((from, to)) = parse_replace_digit(instruction) {
    replace_digit(number, from, to)
  } else {
    anyhow::bail!("Unknown instruction '{instruction}'.");
  }?;

  if excessive {
    Ok(applied)
  } else {
    if applied.ge(&TEN_THOUSAND) {
      Ok(number)
    } else {
      Ok(applied)
    }
  }
}

fn replace_digit(
  number: Number,
  from: Number,
  to: Number,
) -> anyhow::Result<Number> {
  // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
  // {
  //   dbg!(number, from, to);
  // }

  let mut result = ZERO;
  let mut decimal_power = INITIAL_POWER;
  let mut remaining = number;
  let mut digit = remaining.strict_rem(DECIMAL_BASE);
  loop {
    // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
    // {
    //   dbg!("before", result, decimal_power, remaining, digit);
    // }

    if digit == from {
      result = result.saturating_add(to.saturating_mul(decimal_power));
    } else {
      result = result.saturating_add(digit.saturating_mul(decimal_power));
    }

    decimal_power = decimal_power.saturating_mul(DECIMAL_BASE);
    remaining = remaining.div_euclid(DECIMAL_BASE);
    digit = remaining.strict_rem(DECIMAL_BASE);

    // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
    // {
    //   dbg!("after", result, decimal_power, remaining, digit);
    // }

    if remaining.le(&ZERO) {
      break;
    }
  }
  Ok(result)
}

fn convert_from_octal(number: Number) -> anyhow::Result<Number> {
  // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
  // {
  //   dbg!(number);
  // }

  let mut result = ZERO;
  let mut decimal_power = INITIAL_POWER;
  let mut remaining = number;
  let mut digit = number.strict_rem(OCTAL_BASE);
  loop {
    // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
    // {
    //   dbg!("before", result, decimal_power, remaining, digit);
    // }

    result = result.saturating_add(digit.saturating_mul(decimal_power));

    decimal_power = decimal_power.saturating_mul(DECIMAL_BASE);
    remaining = remaining.div_euclid(OCTAL_BASE);
    digit = remaining.strict_rem(OCTAL_BASE);

    // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
    // {
    //   dbg!("after", result, decimal_power, remaining, digit);
    // }

    if remaining.le(&ZERO) {
      break;
    }
  }
  Ok(result)
}

fn divide_digit(number: Number, digit: Number) -> anyhow::Result<Number> {
  Ok(number.div_euclid(digit))
}

fn multiply_digit(number: Number, digit: Number) -> anyhow::Result<Number> {
  Ok(number.saturating_mul(digit))
}

fn push_digit(number: Number, digit: Number) -> anyhow::Result<Number> {
  Ok(number.saturating_mul(DECIMAL_BASE).saturating_add(digit))
}

fn pop_digit(number: Number) -> anyhow::Result<Number> {
  Ok(number.div_euclid(DECIMAL_BASE))
}

fn parse_instructions<'a>(
  input: &'a str,
) -> anyhow::Result<InstructionSet<'a>> {
  Ok(input.split_whitespace().collect::<Vec<_>>())
}

fn parse_push_digit(instruction: Instruction) -> anyhow::Result<Number> {
  parse_single_digit_regex(instruction, PUSH_DIGIT_REGEX.to_owned())
}

fn parse_multiply(instruction: Instruction) -> anyhow::Result<Number> {
  parse_single_digit_regex(instruction, MULTIPLY_REGEX.to_owned())
}

fn parse_divide(instruction: Instruction) -> anyhow::Result<Number> {
  parse_single_digit_regex(instruction, DIVIDE_REGEX.to_owned())
}

fn parse_replace_digit(
  instruction: Instruction,
) -> anyhow::Result<(Number, Number)> {
  parse_double_digit_regex(instruction, REPLACE_DIGIT_REGEX.to_owned())
}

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

fn solve1(input: &str) -> anyhow::Result<Number> {
  sum_parsed_instruction_set_results(input, true, Some(3), true)
}

fn solve2(input: &str) -> anyhow::Result<Number> {
  sum_possible_instruction_set_results(input, false)
}

type Number = usize;

const ZERO: Number = 0;

const ONE: Number = 1;

const TEN_THOUSAND: Number = 10_000;

const INITIAL_POWER: Number = 1;

const DECIMAL_BASE: Number = 10;

const OCTAL_BASE: Number = 8;

type Instruction<'a> = &'a str;

type InstructionSet<'a> = Vec<Instruction<'a>>;

const CONVERT_FROM_OCTAL_INSTRUCTION: Instruction<'static> = "[oct]";

// spellchecker:disable-next-line
const POP_DIGIT_INSTRUCTION: Instruction<'static> = "[bksp]";

fn parse_single_digit_regex(
  instruction: Instruction,
  regex: Regex,
) -> anyhow::Result<Number> {
  regex
    .captures(instruction)
    .ok_or_else(|| {
      anyhow::anyhow!(
        "Regex '{regex}' did not match on instruction '{instruction}'."
      )
    })
    .and_then(|capture| capture
      .get(1)
      .ok_or_else(|| anyhow::anyhow!(
        "Capture 1 not found for single digit regex '{regex}' on instruction '{instruction}'."
      )))
    .and_then(|matched| instruction
      .get(matched.range())
      .ok_or_else(|| anyhow::anyhow!(
        "Instruction '{instruction}' hadn't had the matched range '{:?}'.",
        matched.range(),
      )))
    .and_then(|matched| -> anyhow::Result<Number> {
      Ok(matched.parse::<Number>()?)
    })
}

fn parse_double_digit_regex(
  instruction: Instruction,
  regex: Regex,
) -> anyhow::Result<(Number, Number)> {
  regex
    .captures(instruction)
    .ok_or_else(|| {
      anyhow::anyhow!(
        "Regex '{regex}' did not match on instruction '{instruction}'."
      )
    })
    .and_then(|capture| {
      capture
        .get(1)
        .ok_or_else(|| anyhow::anyhow!(
          "Capture 1 not found for single digit regex '{regex}' on instruction '{instruction}'."
        ))
        .and_then(|matched1| {
          capture
            .get(2)
            .ok_or_else(|| anyhow::anyhow!(
              "Capture 2 not found for single digit regex '{regex}' on instruction '{instruction}'."
            ))
            .map(|matched2| (matched1, matched2))
        })
    })
    .and_then(|(matched1, matched2)| {
      instruction
        .get(matched1.range())
        .ok_or_else(|| anyhow::anyhow!(
          "Instruction '{instruction}' hadn't had the matched range '{:?}'.",
          matched1.range(),
        ))
        .and_then(|matched1| {
        instruction
          .get(matched2.range())
          .ok_or_else(|| anyhow::anyhow!(
            "Instruction '{instruction}' hadn't had the matched range '{:?}'.",
            matched2.range(),
          ))
          .map(|matched2| (matched1, matched2))
      })
    })
    .and_then(|(matched1, matched2)| -> anyhow::Result<(Number, Number)> {
      Ok(matched1.parse::<Number>().and_then(|matched1| {
        matched2
          .parse::<Number>()
          .map(|matched2| (matched1, matched2))
      })?)
    })
}

#[allow(clippy::unwrap_used, reason = "It is a valid regex.")]
pub(crate) static PUSH_DIGIT_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"\[(.*)\]"#).unwrap());

#[allow(clippy::unwrap_used, reason = "It is a valid regex.")]
pub(crate) static MULTIPLY_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"\[\*(.*)\]"#).unwrap());

#[allow(clippy::unwrap_used, reason = "It is a valid regex.")]
pub(crate) static DIVIDE_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"\[\/(.*)\]"#).unwrap());

#[allow(clippy::unwrap_used, reason = "It is a valid regex.")]
pub(crate) static REPLACE_DIGIT_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"\[(.*)->(.*)\]"#).unwrap());

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    // spellchecker:disable-next-line
    assert_eq!(solve1("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap(), 4268);
  }

  #[test]
  fn solves_example2() {
    assert_eq!(
      // spellchecker:disable-next-line
      solve2("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap(),
      35332647
    );
  }

  #[test]
  fn sums_like_1() {
    assert_eq!(
      sum_parsed_instruction_set_results(
        // spellchecker:disable-next-line
        "[9] [*9] [/2] [1->9] [oct] [bksp]",
        true,
        Some(3),
        true
      )
      .unwrap(),
      4268
    );
  }

  #[test]
  fn sums_like_1_non_unique() {
    assert_eq!(
      sum_parsed_instruction_set_results(
        // spellchecker:disable-next-line
        "[9] [*9] [/2] [1->9] [oct] [bksp]",
        true,
        None,
        true
      )
      .unwrap(),
      46305974
    );
  }

  #[test]
  fn sums_like_2() {
    assert_eq!(
      sum_possible_instruction_set_results(
        // spellchecker:disable-next-line
        "[9] [*9] [/2] [1->9] [oct] [bksp]",
        false,
      )
      .unwrap(),
      35332647
    );
  }

  #[test]
  fn applies_instructions() {
    assert_eq!(
      apply_instructions(
        ZERO,
        &parse_instructions("[0->2] [0->2] [/2]").unwrap(),
        true
      )
      .unwrap(),
      1
    );
  }

  #[test]
  fn replaces_digit() {
    assert_eq!(replace_digit(101, 1, 8).unwrap(), 808);
    assert_eq!(replace_digit(0, 0, 8).unwrap(), 8);
  }

  #[test]
  fn converts_from_octal() {
    assert_eq!(convert_from_octal(173).unwrap(), 255);
    assert_eq!(convert_from_octal(123).unwrap(), 173);
  }

  #[test]
  fn divides_digit() {
    assert_eq!(divide_digit(118, 7).unwrap(), 16);
    assert_eq!(divide_digit(16, 7).unwrap(), 2);
  }

  #[test]
  fn multiplies_digit() {
    assert_eq!(multiply_digit(0, 11).unwrap(), 0);
    assert_eq!(multiply_digit(123, 11).unwrap(), 1353);
  }

  #[test]
  fn pushes_digit() {
    assert_eq!(push_digit(0, 3).unwrap(), 3);
    assert_eq!(push_digit(3, 3).unwrap(), 33);
  }

  #[test]
  fn pops_digit() {
    assert_eq!(pop_digit(26).unwrap(), 2);
    assert_eq!(pop_digit(2).unwrap(), 0);
  }

  #[test]
  fn parses_push_digit_instruction() {
    assert_eq!(parse_push_digit("[9]").unwrap(), 9);
  }

  #[test]
  fn parses_replace_digit_instruction() {
    assert_eq!(parse_replace_digit("[1->9]").unwrap(), (1, 9));
  }
}
