//! Reads the input from stdin and prints the answers of both parts to stdout.

use std::{
  collections::{HashMap, HashSet},
  fmt::{Debug, Display},
  io::Read,
  sync::LazyLock,
};

use regex::Regex;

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
  let instructions = try_parse_instructions(input)?;
  let expanded = expand_instructions(instructions.iter());
  let program = create_program(expanded.iter());

  let coordinates = find_coordinates(&program, SHOVEL_LOCATION)?;

  Ok(format!("{},{}", coordinates.x, coordinates.y))
}

fn solve2(input: &str) -> anyhow::Result<String> {
  let instructions = try_parse_instructions(input)?;
  let mut system = create_system(instructions.iter())?;

  let coordinates = solve(&mut system, QUANTUM_UNCERTAINTY_LOCATION)?;
  let coordinates = equation_to_coordinates(coordinates.x, coordinates.y)?;

  Ok(format!("{},{}", coordinates.x, coordinates.y))
}

fn find_coordinates<'a>(
  program: &'a Program<'a>,
  location: Location<'a>,
) -> anyhow::Result<Coordinates> {
  let mut memory = HashMap::new();

  execute(program, &mut memory, location)?;

  let coordinates = memory
    .get(location)
    .ok_or_else(|| anyhow::anyhow!("{location} coordinates not found."))?;

  Ok(*coordinates)
}

fn execute<'a>(
  program: &Program<'a>,
  memory: &mut Memory<'a>,
  location: Location<'a>,
) -> anyhow::Result<()> {
  while !memory.contains_key(location) {
    let mut executed = false;
    for (location, instructions) in program {
      if memory.contains_key(location) {
        continue;
      }

      for instruction in instructions {
        if instruction.execute(memory)? {
          executed = true;
        }
      }
    }

    if !executed {
      anyhow::bail!("{location} not found.");
    }
  }

  Ok(())
}

fn solve<'a>(
  system: &mut System<'a>,
  location: Location<'a>,
) -> anyhow::Result<EquationCoordinates> {
  let mut solved = HashMap::new();
  for equation in system.iter_mut() {
    for (subterm, solution) in solved.iter() {
      if equation.terms.contains_key(subterm) {
        equation.substitute(solution, subterm)?;
      }
    }
    let Some(subterm) = equation.terms.keys().next() else {
      continue;
    };
    for solution in solved.values_mut() {
      if solution.terms.contains_key(subterm) {
        solution.substitute(equation, subterm)?;
      }
    }
    solved.insert(subterm, equation.clone());
  }

  let equation = solved
    .get(&location)
    .ok_or_else(|| anyhow::anyhow!("No solution found for {location}."))?;

  let coefficient =
    negate_equation_coordinates(*equation.terms.get(location).ok_or_else(
      || anyhow::anyhow!("Equation does not contain {location}."),
    )?);

  Ok(divide_equation_coordinates(equation.constant, coefficient))
}

fn create_system<'a>(
  instructions: impl Iterator<Item = &'a Instruction<'a>>,
) -> anyhow::Result<System<'a>> {
  let mut system = Vec::new();
  for instruction in instructions {
    system.push(instruction.equation()?);
  }
  system.sort_by_key(|equation| equation.terms.len());
  Ok(system)
}

fn expand_instructions<'a>(
  instructions: impl Iterator<Item = &'a Instruction<'a>>,
) -> Expansion<'a> {
  let mut expansion = instructions.cloned().collect::<HashSet<_>>();
  let mut grown: usize = 0;
  loop {
    for instruction in expansion.clone() {
      for expanded in instruction.expand() {
        if expansion.insert(expanded.clone()) {
          grown = grown.saturating_add(1);
        }
      }
    }

    if grown == 0 {
      break;
    }

    grown = 0;
  }

  expansion
}

fn create_program<'a>(
  instructions: impl Iterator<Item = &'a Instruction<'a>>,
) -> Program<'a> {
  let mut program: Program<'a> = HashMap::new();
  for instruction in instructions {
    let binder = instruction.binder();
    if let Some(program_instructions) = program.get_mut(binder) {
      program_instructions.push(instruction.clone());
    } else {
      program.insert(binder, vec![instruction.clone()]);
    }
  }

  program
}

fn try_parse_instructions<'a>(
  input: &'a str,
) -> anyhow::Result<Vec<Instruction<'a>>> {
  let mut instructions = Vec::new();
  for line in input.trim().lines() {
    instructions.push(try_parse_instruction(line.trim())?);
  }
  Ok(instructions)
}

fn try_parse_instruction<'a>(
  instruction: &'a str,
) -> anyhow::Result<Instruction<'a>> {
  if let Some(absolute_instruction) =
    try_parse_absolute_position_instruction(instruction)?
  {
    return Ok(Instruction::Absolute(absolute_instruction));
  }
  if let Some(relative_instruction) =
    try_parse_relative_position_instruction(instruction)?
  {
    return Ok(Instruction::Relative(relative_instruction));
  }
  if let Some(halfway_instruction) =
    try_parse_halfway_position_instruction(instruction)?
  {
    return Ok(Instruction::Halfway(halfway_instruction));
  }

  anyhow::bail!("Unknown '{instruction}'.");
}

fn try_parse_absolute_position_instruction<'a>(
  instruction: &'a str,
) -> anyhow::Result<Option<AbsoluteInstruction<'a>>> {
  let regex = &ABSOLUTE_POSITION_INSTRUCTION_REGEX;
  let Some(captures) = regex.captures(instruction) else {
    return Ok(None);
  };

  let (Some(location), Some(x), Some(y)) =
    (captures.get(1), captures.get(2), captures.get(3))
  else {
    anyhow::bail!("Malformed absolute position in '{instruction}'.")
  };

  Ok(Some(AbsoluteInstruction {
    binder: instruction.get(location.range()).ok_or_else(|| {
      anyhow::anyhow!("Malformed match of location in '{instruction}'.")
    })?,
    x: instruction
      .get(x.range())
      .ok_or_else(|| {
        anyhow::anyhow!("Malformed match of X in '{instruction}'.")
      })?
      .parse::<Coordinate>()?,
    y: instruction
      .get(y.range())
      .ok_or_else(|| {
        anyhow::anyhow!("Malformed match of Y in '{instruction}'.")
      })?
      .parse::<Coordinate>()?,
  }))
}

fn try_parse_relative_position_instruction<'a>(
  instruction: &'a str,
) -> anyhow::Result<Option<RelativeInstruction<'a>>> {
  let regex = &RELATIVE_POSITION_INSTRUCTION_REGEX;
  let Some(captures) = regex.captures(instruction) else {
    return Ok(None);
  };

  let (Some(location), Some(x), Some(y), Some(relation)) = (
    captures.get(1),
    captures.get(2),
    captures.get(3),
    captures.get(4),
  ) else {
    anyhow::bail!("Malformed relative position in '{instruction}'.")
  };

  Ok(Some(RelativeInstruction {
    binder: instruction.get(location.range()).ok_or_else(|| {
      anyhow::anyhow!("Malformed match of location in '{instruction}'.")
    })?,
    x: parse_difference(instruction.get(x.range()).ok_or_else(|| {
      anyhow::anyhow!("Malformed match of X in '{instruction}'.")
    })?)?,
    y: parse_difference(instruction.get(y.range()).ok_or_else(|| {
      anyhow::anyhow!("Malformed match of Y in '{instruction}'.")
    })?)?,
    relation: instruction.get(relation.range()).ok_or_else(|| {
      anyhow::anyhow!("Malformed match of relation in '{instruction}'.")
    })?,
  }))
}

fn try_parse_halfway_position_instruction<'a>(
  instruction: &'a str,
) -> anyhow::Result<Option<HalfwayInstruction<'a>>> {
  let regex = &HALFWAY_POSITION_INSTRUCTION_REGEX;
  let Some(captures) = regex.captures(instruction) else {
    return Ok(None);
  };

  let (Some(location), Some(lhs), Some(rhs)) =
    (captures.get(1), captures.get(2), captures.get(3))
  else {
    anyhow::bail!("Malformed halfway position in '{instruction}'.")
  };

  Ok(Some(HalfwayInstruction {
    binder: instruction.get(location.range()).ok_or_else(|| {
      anyhow::anyhow!("Malformed match of location in '{instruction}'.")
    })?,
    lhs: instruction.get(lhs.range()).ok_or_else(|| {
      anyhow::anyhow!("Malformed match of lhs in '{instruction}'.")
    })?,
    rhs: instruction.get(rhs.range()).ok_or_else(|| {
      anyhow::anyhow!("Malformed match of rhs in '{instruction}'.")
    })?,
  }))
}

fn parse_difference(difference: &str) -> anyhow::Result<Difference> {
  if difference.starts_with('-') {
    Ok(
      difference
        .get(1..)
        .ok_or_else(|| {
          anyhow::anyhow!("{difference} contains no number after minus sign.")
        })?
        .parse::<Difference>()
        .map_err(|_| anyhow::anyhow!("{difference} is not a number."))?
        .saturating_neg(),
    )
  } else if difference.starts_with('+') {
    Ok(
      difference
        .get(1..)
        .ok_or_else(|| {
          anyhow::anyhow!("{difference} contains no number after plus sign.")
        })?
        .parse::<Difference>()
        .map_err(|_| anyhow::anyhow!("{difference} is not a number."))?,
    )
  } else {
    anyhow::bail!("{difference} cannot be parsed.")
  }
}

fn halfway(lhs: Coordinates, rhs: Coordinates) -> anyhow::Result<Coordinates> {
  Ok(Coordinates {
    x: lhs.x.saturating_add(rhs.x).strict_div(2),
    y: lhs.y.saturating_add(rhs.y).strict_div(2),
  })
}

fn extend(
  start: Coordinates,
  half: Coordinates,
) -> anyhow::Result<Coordinates> {
  let x_difference = difference(start.x, half.x)?;
  let y_difference = difference(start.y, half.y)?;
  let coordinates = Coordinates {
    x: apply_difference(half.x, x_difference)?,
    y: apply_difference(half.y, y_difference)?,
  };
  Ok(coordinates)
}

fn difference(lhs: Coordinate, rhs: Coordinate) -> anyhow::Result<Difference> {
  let lhs_difference = TryInto::<Difference>::try_into(lhs)?;
  let rhs_difference = TryInto::<Difference>::try_into(rhs)?;
  let difference = rhs_difference.saturating_sub(lhs_difference);
  Ok(difference)
}

fn apply_difference(
  coordinate: Coordinate,
  difference: Difference,
) -> anyhow::Result<Coordinate> {
  let coordinate_as_difference = TryInto::<Difference>::try_into(coordinate)?;
  let applied = coordinate_as_difference.saturating_add(difference);
  let result = TryInto::<Coordinate>::try_into(applied)?;
  Ok(result)
}

fn coordinates_to_equation(
  x: Coordinate,
  y: Coordinate,
) -> anyhow::Result<EquationCoordinates> {
  let x = f64::from(u32::try_from(x)?);
  let y = f64::from(u32::try_from(y)?);
  Ok(EquationCoordinates { x, y })
}

fn difference_to_equation(
  x: Difference,
  y: Difference,
) -> anyhow::Result<EquationCoordinates> {
  let x = f64::from(i32::try_from(x)?);
  let y = f64::from(i32::try_from(y)?);
  Ok(EquationCoordinates { x, y })
}
#[allow(
  clippy::as_conversions,
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "Range is checked and there is no TryFrom<f64>."
)]
fn equation_to_coordinates(
  x: EquationCoordinate,
  y: EquationCoordinate,
) -> anyhow::Result<Coordinates> {
  let rounded = x.round();
  anyhow::ensure!(
    (0.0..=f64::from(u32::MAX)).contains(&rounded),
    "{x} is not a coordinate."
  );
  let rounded = y.round();
  anyhow::ensure!(
    (0.0..=f64::from(u32::MAX)).contains(&rounded),
    "{y} is not a coordinate."
  );
  Ok(Coordinates {
    x: x as Coordinate,
    y: y as Coordinate,
  })
}
fn negate_equation_coordinates(
  coordinates: EquationCoordinates,
) -> EquationCoordinates {
  EquationCoordinates {
    x: -coordinates.x,
    y: -coordinates.y,
  }
}

fn add_equation_coordinates(
  lhs: EquationCoordinates,
  rhs: EquationCoordinates,
) -> EquationCoordinates {
  EquationCoordinates {
    x: lhs.x + rhs.x,
    y: lhs.y + rhs.y,
  }
}

fn multiply_equation_coordinates(
  lhs: EquationCoordinates,
  rhs: EquationCoordinates,
) -> EquationCoordinates {
  EquationCoordinates {
    x: lhs.x * rhs.x,
    y: lhs.y * rhs.y,
  }
}

fn divide_equation_coordinates(
  lhs: EquationCoordinates,
  rhs: EquationCoordinates,
) -> EquationCoordinates {
  EquationCoordinates {
    x: lhs.x / rhs.x,
    y: lhs.y / rhs.y,
  }
}

fn is_equation_zero(coordinates: EquationCoordinates) -> bool {
  coordinates.x.abs() <= EPSILON.x && coordinates.y.abs() <= EPSILON.y
}

type System<'a> = Vec<Equation<'a>>;

type Program<'a> = HashMap<Location<'a>, Vec<Instruction<'a>>>;

type Expansion<'a> = HashSet<Instruction<'a>>;

type Memory<'a> = HashMap<Location<'a>, Coordinates>;

type Location<'a> = &'a str;

type Coordinate = usize;

type Difference = i64;

const SHOVEL_LOCATION: Location<'static> = "SHOVEL";

const QUANTUM_UNCERTAINTY_LOCATION: Location<'static> = "X";

type EquationCoordinate = f64;

#[derive(Debug, Clone, Copy, PartialEq)]
struct EquationCoordinates {
  x: EquationCoordinate,
  y: EquationCoordinate,
}

impl Display for EquationCoordinates {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str("(")?;
    std::fmt::Display::fmt(&self.x, f)?;
    f.write_str(",")?;
    std::fmt::Display::fmt(&self.y, f)?;
    f.write_str(")")?;
    Ok(())
  }
}

const EQUATION_ZERO: EquationCoordinates =
  EquationCoordinates { x: 0.0, y: 0.0 };

const EQUATION_ONE: EquationCoordinates =
  EquationCoordinates { x: 1.0, y: 1.0 };

const EQUATION_NEGATIVE_ONE: EquationCoordinates =
  EquationCoordinates { x: -1.0, y: -1.0 };

const EQUATION_TWO: EquationCoordinates =
  EquationCoordinates { x: 2.0, y: 2.0 };

const EQUATION_HALF: EquationCoordinates =
  EquationCoordinates { x: 0.5, y: 0.5 };

const EPSILON: EquationCoordinates = EquationCoordinates { x: 1e-9, y: 1e-9 };

#[derive(Debug, Clone, PartialEq)]
struct Equation<'a> {
  terms: HashMap<Location<'a>, EquationCoordinates>,
  constant: EquationCoordinates,
}

impl<'a> Display for Equation<'a> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str("0 = ")?;

    for (term, coefficient) in self.terms.iter() {
      std::fmt::Display::fmt(&coefficient, f)?;
      f.write_str(" * ")?;
      std::fmt::Display::fmt(term, f)?;
      f.write_str(" + ")?;
    }

    std::fmt::Display::fmt(&self.constant, f)?;

    Ok(())
  }
}

impl<'a> Equation<'a> {
  fn substitute(
    &mut self,
    other: &Equation<'a>,
    term: &Location<'a>,
  ) -> anyhow::Result<()> {
    let Some(other_term_coefficient) = other.terms.get(term).cloned() else {
      anyhow::bail!("{term} not found in {other}");
    };
    let Some(self_term_coefficient) = self.terms.remove(term) else {
      anyhow::bail!("{term} not found in {self}");
    };

    for (subterm, other_subterm_coefficient) in
      other.terms.iter().filter(|(subterm, _)| *subterm != term)
    {
      let mut new_subterm_coefficient = multiply_equation_coordinates(
        self_term_coefficient,
        divide_equation_coordinates(
          negate_equation_coordinates(*other_subterm_coefficient),
          other_term_coefficient,
        ),
      );
      if let Some(old_subterm_coefficient) = self.terms.get(subterm) {
        new_subterm_coefficient = add_equation_coordinates(
          *old_subterm_coefficient,
          new_subterm_coefficient,
        );
      }
      if is_equation_zero(new_subterm_coefficient) {
        self.terms.remove(subterm);
      } else {
        self.terms.insert(subterm, new_subterm_coefficient);
      }
    }

    self.constant = add_equation_coordinates(
      self.constant,
      multiply_equation_coordinates(
        self_term_coefficient,
        divide_equation_coordinates(
          negate_equation_coordinates(other.constant),
          other_term_coefficient,
        ),
      ),
    );

    Ok(())
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Instruction<'a> {
  Absolute(AbsoluteInstruction<'a>),
  Relative(RelativeInstruction<'a>),
  Halfway(HalfwayInstruction<'a>),
  Extend(ExtendInstruction<'a>),
}

impl<'a> Display for Instruction<'a> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Instruction::Absolute(AbsoluteInstruction { binder, x, y }) => {
        std::fmt::Display::fmt(binder, f)?;
        f.write_str(" = (")?;
        std::fmt::Display::fmt(x, f)?;
        f.write_str(",")?;
        std::fmt::Display::fmt(y, f)?;
        f.write_str(")")?;
      }
      Instruction::Relative(RelativeInstruction {
        binder,
        x,
        y,
        relation,
      }) => {
        std::fmt::Display::fmt(binder, f)?;
        f.write_str(" = (")?;
        std::fmt::Display::fmt(x, f)?;
        f.write_str(",")?;
        std::fmt::Display::fmt(y, f)?;
        f.write_str(") + ")?;
        std::fmt::Display::fmt(relation, f)?;
      }
      Instruction::Halfway(HalfwayInstruction { binder, lhs, rhs }) => {
        std::fmt::Display::fmt(binder, f)?;
        f.write_str(" = (")?;
        std::fmt::Display::fmt(lhs, f)?;
        f.write_str(" + ")?;
        std::fmt::Display::fmt(rhs, f)?;
        f.write_str(") * 0.5")?;
      }
      Instruction::Extend(ExtendInstruction { binder, side, half }) => {
        std::fmt::Display::fmt(binder, f)?;
        f.write_str(" = -1 * ")?;
        std::fmt::Display::fmt(side, f)?;
        f.write_str(" + 2 * ")?;
        std::fmt::Display::fmt(half, f)?;
      }
    };

    Ok(())
  }
}

impl<'a> Instruction<'a> {
  fn binder(&self) -> Location<'a> {
    match self {
      Instruction::Absolute(absolute_position_instruction) => {
        absolute_position_instruction.binder
      }
      Instruction::Relative(relative_position_instruction) => {
        relative_position_instruction.binder
      }
      Instruction::Halfway(halfway_position_instruction) => {
        halfway_position_instruction.binder
      }
      Instruction::Extend(extend_instruction) => extend_instruction.binder,
    }
  }

  fn equation(&self) -> anyhow::Result<Equation<'a>> {
    let mut equation = Equation {
      terms: HashMap::new(),
      constant: EQUATION_ZERO,
    };
    match self {
      Instruction::Absolute(AbsoluteInstruction { binder, x, y }) => {
        equation.terms.insert(*binder, EQUATION_NEGATIVE_ONE);
        equation.constant = coordinates_to_equation(*x, *y)?;
      }
      Instruction::Relative(RelativeInstruction {
        binder,
        x,
        y,
        relation,
      }) => {
        equation.terms.insert(binder, EQUATION_NEGATIVE_ONE);
        equation.terms.insert(relation, EQUATION_ONE);
        equation.constant = difference_to_equation(*x, *y)?;
      }
      Instruction::Halfway(HalfwayInstruction { binder, lhs, rhs }) => {
        equation.terms.insert(binder, EQUATION_NEGATIVE_ONE);
        equation.terms.insert(lhs, EQUATION_HALF);
        equation.terms.insert(rhs, EQUATION_HALF);
      }
      Instruction::Extend(ExtendInstruction { binder, side, half }) => {
        equation.terms.insert(binder, EQUATION_NEGATIVE_ONE);
        equation.terms.insert(side, EQUATION_NEGATIVE_ONE);
        equation.terms.insert(half, EQUATION_TWO);
      }
    };

    Ok(equation)
  }

  fn expand(&self) -> Vec<Instruction<'a>> {
    match self {
      Instruction::Absolute(_) => vec![],
      Instruction::Relative(RelativeInstruction {
        binder,
        x,
        y,
        relation,
      }) => {
        vec![Instruction::Relative(RelativeInstruction {
          binder: relation,
          x: x.saturating_neg(),
          y: y.saturating_neg(),
          relation: binder,
        })]
      }
      Instruction::Halfway(HalfwayInstruction { binder, lhs, rhs }) => vec![
        Instruction::Extend(ExtendInstruction {
          binder: lhs,
          side: rhs,
          half: binder,
        }),
        Instruction::Extend(ExtendInstruction {
          binder: rhs,
          side: lhs,
          half: binder,
        }),
      ],
      Instruction::Extend(ExtendInstruction { binder, side, half }) => {
        vec![
          Instruction::Halfway(HalfwayInstruction {
            binder: half,
            lhs: side,
            rhs: binder,
          }),
          Instruction::Extend(ExtendInstruction {
            binder: side,
            side: binder,
            half,
          }),
        ]
      }
    }
  }

  fn execute(&self, memory: &mut Memory<'a>) -> anyhow::Result<bool> {
    match self {
      Instruction::Absolute(AbsoluteInstruction { binder, x, y }) => {
        memory.insert(binder, Coordinates { x: *x, y: *y });
        Ok(true)
      }
      Instruction::Relative(RelativeInstruction {
        binder,
        x,
        y,
        relation,
      }) => {
        if let Some(relation_coordinates) = memory.get(relation) {
          memory.insert(
            binder,
            Coordinates {
              x: apply_difference(relation_coordinates.x, *x)?,
              y: apply_difference(relation_coordinates.y, *y)?,
            },
          );
          Ok(true)
        } else {
          Ok(false)
        }
      }
      Instruction::Halfway(HalfwayInstruction { binder, lhs, rhs }) => {
        if let (Some(lhs_coordinates), Some(rhs_coordinates)) =
          (memory.get(lhs), memory.get(rhs))
        {
          memory.insert(binder, halfway(*lhs_coordinates, *rhs_coordinates)?);
          Ok(true)
        } else {
          Ok(false)
        }
      }
      Instruction::Extend(ExtendInstruction { binder, side, half }) => {
        if let (Some(side_coordinates), Some(half_coordinates)) =
          (memory.get(side), memory.get(half))
        {
          memory.insert(binder, extend(*side_coordinates, *half_coordinates)?);
          Ok(true)
        } else {
          Ok(false)
        }
      }
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct AbsoluteInstruction<'a> {
  binder: Location<'a>,
  x: Coordinate,
  y: Coordinate,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct RelativeInstruction<'a> {
  binder: Location<'a>,
  x: Difference,
  y: Difference,
  relation: Location<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct HalfwayInstruction<'a> {
  binder: Location<'a>,
  lhs: Location<'a>,
  rhs: Location<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ExtendInstruction<'a> {
  binder: Location<'a>,
  side: Location<'a>,
  half: Location<'a>,
}

#[derive(Debug, Clone, Copy)]
struct Coordinates {
  x: Coordinate,
  y: Coordinate,
}

#[allow(clippy::unwrap_used, reason = "It is a valid regex.")]
static ABSOLUTE_POSITION_INSTRUCTION_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"([A-Z]+) is at ([0-9]+),([0-9]+)"#).unwrap());

#[allow(clippy::unwrap_used, reason = "It is a valid regex.")]
static RELATIVE_POSITION_INSTRUCTION_REGEX: LazyLock<Regex> =
  LazyLock::new(|| {
    Regex::new(r#"([A-Z]+) is ([+-][0-9]+),([+-][0-9]+) from ([A-Z]+)"#)
      .unwrap()
  });

#[allow(clippy::unwrap_used, reason = "It is a valid regex.")]
static HALFWAY_POSITION_INSTRUCTION_REGEX: LazyLock<Regex> =
  LazyLock::new(|| {
    Regex::new(r#"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)"#).unwrap()
  });

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    assert_eq!(
      solve1(
        r#"
          A is at 10606,13707
          B is +17,-161 from A
          C is -91,+60 from D
          E is at 10379,13888
          G is +0,-0 from H
          SHOVEL is between F and C
          F is at 9960,13817
          D is between E and B
        "#
      )
      .unwrap(),
      "10185,13797"
    );
  }

  #[test]
  fn solves_expanded() {
    assert_eq!(
      solve2(
        r#"
          A is at 2,2
          M is at 5,5
          M is between A and X
        "#
      )
      .unwrap(),
      "8,8"
    );
    assert_eq!(
      solve2(
        r#"
          A is at 0,0
          B is +6,+0 from X
          X is between A and B
        "#
      )
      .unwrap(),
      "6,0"
    );
  }
}
