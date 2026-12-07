//! Reads the input from stdin and prints the answers of both parts to stdout.

use std::{
  collections::{HashMap, HashSet},
  io::Read,
};

type Id = usize;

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
  let Parsed { connections, .. } = parse(input)?;

  let area = connections.len();
  let square_edge_size = area.isqrt();
  let steps = square_edge_size.saturating_div(2);
  // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
  // {
  //   dbg!(area, square_edge_size, steps);
  // }

  let (mut current, mut connected) = connections
    .iter()
    .filter(|(_, connected)| connected.len() == 2)
    .map(|(id, connected)| (*id, connected))
    .min_by_key(|(id, _)| *id)
    .ok_or_else(|| anyhow::anyhow!("No edge found"))?;
  let mut top = *connected.iter().min().ok_or_else(|| {
    anyhow::anyhow!("Starting vertex {current} has no right connection.")
  })?;
  let mut left = *connected.iter().max().ok_or_else(|| {
    anyhow::anyhow!("Starting vertex {current} has no bottom connection.")
  })?;
  // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
  // {
  //   dbg!(current, connected, top, left);
  // }
  for _ in 0..steps {
    let top_left_common = connections
      .get(&top)
      .ok_or_else(|| anyhow::anyhow!("Unknown vertex {top}."))?
      .intersection(
        connections
          .get(&left)
          .ok_or_else(|| anyhow::anyhow!("Unknown vertex {left}."))?,
      )
      .filter(|common| **common != current)
      .collect::<HashSet<_>>();
    anyhow::ensure!(
      top_left_common.len() == 1,
      "Vertices {top} and {left} should have one common connection that is not {current}."
    );
    current = **top_left_common.iter().next().ok_or_else(|| {
      anyhow::anyhow!("Vertices {left} and {top} have no common connection.")
    })?;
    connected = connections
      .get(&current)
      .ok_or_else(|| anyhow::anyhow!("Unknown vertex {current}."))?;
    {
      let next_top = *connected
        .iter()
        .filter(|connected| **connected != top && **connected != left)
        .min()
        .ok_or_else(|| {
          anyhow::anyhow!("Vertex {current} has no right connection.")
        })?;
      let next_left = *connected
        .iter()
        .filter(|connected| **connected != top && **connected != left)
        .max()
        .ok_or_else(|| {
          anyhow::anyhow!("Vertex {current} has no bottom connection.")
        })?;
      top = next_top;
      left = next_left;
    }
    // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
    // {
    //   dbg!(current, connected, top, left);
    // }
  }

  Ok(current.to_string())
}

fn solve2(input: &str) -> anyhow::Result<String> {
  let Parsed {
    connections,
    orientation,
    goal,
  } = parse(input)?;

  let mut distances = vec![];
  for coordinates in orientation {
    distances.push(TriangulationDistance {
      coordinates,
      distance: manhattan_distance(&connections, coordinates, goal)?,
    });
  }

  let triangulation = triangulate(
    distances.try_into().map_err(|_| {
      anyhow::anyhow!("Parsed input did not contain three coordinates.")
    })?,
    goal,
  )?;

  Ok(format!("{},{}", triangulation.x, triangulation.y))
}

fn triangulate(
  distances: [TriangulationDistance; 3],
  goal: usize,
) -> anyhow::Result<Coordinates> {
  let coronas = distances.map(
    |TriangulationDistance {
       coordinates,
       distance,
     }| {
      (0..=distance.saturating_mul(2))
        .flat_map(|right| -> Box<dyn Iterator<Item = CoronaCoordinates>> {
          let pos_x = right.saturating_sub(distance);
          let neg_x = distance.saturating_sub(right);
          if neg_x > coordinates.x {
            return Box::new(std::iter::empty());
          }

          let x = coordinates.x.saturating_add(pos_x).saturating_sub(neg_x);

          let up = distance.saturating_sub(right.abs_diff(distance));

          let mut iter: Box<dyn Iterator<Item = CoronaCoordinates>> =
            Box::new(std::iter::once(CoronaCoordinates {
              x,
              y: coordinates.y.saturating_add(up),
            }));

          if coordinates.y > up && up != 0 {
            iter = Box::new(iter.chain(std::iter::once(CoronaCoordinates {
              x,
              y: coordinates.y.saturating_sub(up),
            })));
          }

          iter
        })
        .collect::<Vec<_>>()
    },
  );
  // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
  // {
  //   let coronas_with_start = coronas
  //     .iter()
  //     .zip(distances)
  //     .flat_map(|(corona, distance)| {
  //       corona.iter().map(move |coordinate| (distance, coordinate))
  //     })
  //     .collect::<Vec<_>>();
  //   dbg!(&coronas_with_start);
  // }

  let common = coronas
    .into_iter()
    .reduce(|common, corona| {
      common
        .into_iter()
        .collect::<HashSet<_>>()
        .intersection(&corona.into_iter().collect::<HashSet<_>>())
        .cloned()
        .collect()
    })
    .ok_or_else(|| anyhow::anyhow!("Coordinates of {goal} not found."))?;
  // #[allow(clippy::dbg_macro, reason = "Temporary debug.")]
  // {
  //   dbg!(&common);
  // }
  anyhow::ensure!(
    common.len() == 1,
    "There should only be one common corona coordinate in {common:?}."
  );

  let coordinates = *common
    .first()
    .ok_or_else(|| anyhow::anyhow!("Common corona coordinate not found."))?;
  Ok(Coordinates {
    id: goal,
    x: coordinates.x,
    y: coordinates.y,
  })
}

fn manhattan_distance(
  connections: &HashMap<usize, HashSet<usize>>,
  start: Coordinates,
  end: usize,
) -> anyhow::Result<usize> {
  let mut distance = 0;
  if start.id == end {
    return Ok(distance);
  }
  let mut visited = HashSet::new();
  visited.insert(start.id);
  distance = 1;

  let mut current = connections
    .get(&start.id)
    .ok_or_else(|| anyhow::anyhow!("Unknown vertex {}.", start.id))?
    .iter()
    .cloned()
    .collect::<HashSet<_>>();
  loop {
    let mut next = HashSet::new();
    for current in current.iter() {
      if *current == end {
        return Ok(distance);
      }

      if visited.contains(current) {
        continue;
      }
      visited.insert(*current);

      next.extend(
        connections
          .get(current)
          .ok_or_else(|| anyhow::anyhow!("Unknown vertex {}.", start.id))?
          .iter()
          .cloned(),
      );
    }
    if next.is_empty() {
      break;
    }

    current = next;
    distance = distance.saturating_add(1);
  }

  anyhow::bail!("Vertex {end} not found.");
}

fn parse(input: &str) -> anyhow::Result<Parsed> {
  let mut connections = HashMap::<usize, HashSet<usize>>::new();
  let mut coordinates = vec![];
  let mut goal = None;
  for line in input.split_whitespace() {
    if line.starts_with('#') {
      let mut split = line.trim_start_matches('#').split('-');
      let id = split
        .next()
        .ok_or_else(|| anyhow::anyhow!("Line {line} contains no vertex."))?
        .parse::<Id>()?;
      let (x, y) = {
        let mut iter = split
          .next()
          .ok_or_else(|| {
            anyhow::anyhow!("Line {line} contains no coordinates.")
          })?
          .split(',');
        (
          iter
            .next()
            .ok_or_else(|| {
              anyhow::anyhow!("Line {line} contains no X coordinate.")
            })?
            .parse::<usize>()?,
          iter
            .next()
            .ok_or_else(|| {
              anyhow::anyhow!("Line {line} contains no Y coordinate.")
            })?
            .parse::<usize>()?,
        )
      };
      coordinates.push(Coordinates { id, x, y });
    } else if line.starts_with('?') {
      goal = Some(line.trim_start_matches('?').parse::<usize>()?);
    } else {
      let mut split = line.split('-');
      let lhs = split
        .next()
        .ok_or_else(|| anyhow::anyhow!("Line {line} contains no vertex."))?
        .parse::<Id>()?;
      for rhs in split
        .next()
        .ok_or_else(|| anyhow::anyhow!("Line {line} contains no connections."))?
        .split(',')
      {
        let rhs = rhs.parse::<Id>()?;
        if let Some(lhs_connected) = connections.get_mut(&lhs) {
          lhs_connected.insert(rhs);
        } else {
          let mut lhs_connected = HashSet::new();
          lhs_connected.insert(rhs);
          connections.insert(lhs, lhs_connected);
        }
        if let Some(rhs_connected) = connections.get_mut(&rhs) {
          rhs_connected.insert(lhs);
        } else {
          let mut rhs_connected = HashSet::new();
          rhs_connected.insert(lhs);
          connections.insert(rhs, rhs_connected);
        }
      }
    }
  }

  Ok(Parsed {
    connections,
    orientation: coordinates.try_into().map_err(|_| {
      anyhow::anyhow!("Input didn't contain three coordinates.")
    })?,
    goal: goal
      .ok_or_else(|| anyhow::anyhow!("Input didn't contain a goal."))?,
  })
}

#[derive(Debug, Clone)]
struct Parsed {
  connections: HashMap<usize, HashSet<usize>>,
  orientation: [Coordinates; 3],
  goal: usize,
}

#[derive(Debug, Clone, Copy)]
struct TriangulationDistance {
  coordinates: Coordinates,
  distance: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coordinates {
  id: usize,
  x: usize,
  y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct CoronaCoordinates {
  x: usize,
  y: usize,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    assert_eq!(
      solve1(
        r#"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3

        #1-11,20
        #2-10,22
        #3-12,20

        ?7
      "#
      )
      .unwrap(),
      "6"
    );
  }

  #[test]
  fn solves_example2() {
    assert_eq!(
      solve2(
        r#"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3

        #1-11,20
        #2-10,22
        #3-12,20

        ?7
      "#
      )
      .unwrap(),
      "12,22"
    );
  }
}
