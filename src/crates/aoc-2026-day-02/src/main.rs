//! Computes robot program distance.

use std::io::Read;

type Distance = usize;
type Waypoint = char;
type Position = i32;

const INITIAL: Waypoint = 'r';
const WAYPOINTS: Position = 6;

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

fn solve1(input: &str) -> anyhow::Result<Distance> {
  Ok(
    input
      .trim()
      .chars()
      .try_fold(
        (0, INITIAL),
        |(distance, last), next| -> anyhow::Result<(Distance, Waypoint)> {
          let last_position = position(last)?;
          let next_position = position(next)?;
          let position_difference = next_position.saturating_sub(last_position);

          if position_difference > 0 {
            return Ok((
              distance.saturating_add(position_difference.try_into()?),
              next,
            ));
          }

          Ok((
            distance.saturating_add(
              WAYPOINTS.saturating_add(position_difference).try_into()?,
            ),
            next,
          ))
        },
      )?
      .0,
  )
}

fn solve2(input: &str) -> anyhow::Result<Distance> {
  let mut waypoints = input.trim().chars().try_fold(
    Vec::new(),
    |mut waypoints, waypoint| -> anyhow::Result<_> {
      waypoints.push((waypoint, position(waypoint)?));
      Ok(waypoints)
    },
  )?;
  waypoints.sort_by_key(|(waypoint, position)| {
    if *waypoint == INITIAL {
      -1
    } else {
      WAYPOINTS.saturating_sub(*position)
    }
  });
  let waypoints_string = waypoints
    .iter()
    .map(|(waypoint, _)| *waypoint)
    .collect::<String>();
  solve1(waypoints_string.as_str())
}

fn position(waypoint: Waypoint) -> anyhow::Result<Position> {
  Ok(match waypoint {
    'r' => 1,
    'o' => 2,
    'y' => 3,
    'g' => 4,
    'b' => 5,
    'v' => 6,
    _ => {
      anyhow::bail!("Unknown waypoint {waypoint}");
    }
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    // spellchecker:disable-next-line
    assert_eq!(solve1("obbvb").unwrap(), 16);
  }

  #[test]
  fn solves_example2() {
    // spellchecker:disable-next-line
    assert_eq!(solve2("rybryb").unwrap(), 32);
    // spellchecker:disable-next-line
    assert_eq!(solve2("vrvbvg").unwrap(), 33);
    // spellchecker:disable-next-line
    assert_eq!(solve2("groovyyoyo").unwrap(), 55);
    // spellchecker:disable-next-line
    assert_eq!(solve2("roygbvroygbvroygbv").unwrap(), 103);
  }
}
