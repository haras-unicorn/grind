//! Reads the input from stdin and prints the answer to stdout.

use std::io::Read;

fn solve2(input: &str) -> anyhow::Result<Count> {
  let grid = input
    .trim()
    .lines()
    .map(|line| line.trim().chars().collect::<Vec<_>>())
    .collect::<Vec<_>>();

  #[allow(clippy::print_stderr, reason = "temporary")]
  {
    let grid = print::Grid(&grid);
    eprintln!("# Input\n\nGrid:\n\n```txt\n{}```\n", grid);
  }

  let get_tile = |coordinates: Coordinates| -> anyhow::Result<Tile> {
    let line = grid.get(coordinates.row).ok_or_else(|| {
      anyhow::anyhow!("Row {} is out of bounds.", coordinates.row)
    })?;
    Ok(*line.get(coordinates.column).ok_or_else(|| {
      anyhow::anyhow!("Column {} is out of bounds", coordinates.column)
    })?)
  };

  grid.iter().enumerate().rev().skip(1).rev().try_fold(
    INITIAL,
    |count, (northwest_row, north_line)| -> anyhow::Result<Count> {
      north_line.iter().enumerate().rev().skip(1).rev().try_fold(
        count,
        |count, (northwest_column, northwest_tile)| -> anyhow::Result<Count> {
          if *northwest_tile == EMPTY {
            return Ok(count);
          }

          let northwest = Coordinates {
            row: northwest_row,
            column: northwest_column,
          };

          let starting_northeast_column = northwest_column.saturating_add(1);
          let maximum_square_edge_column_component =
            north_line.len().saturating_sub(northwest_column);
          let ending_northeast_column = starting_northeast_column
            .saturating_add(maximum_square_edge_column_component)
            .saturating_sub(1);

          #[allow(clippy::print_stderr, reason = "temporary")]
          {
            eprintln!(
              "## Searching for squares starting on north row {} and west column {} in eastern column range {}..{} due to maximum square edge column component {}.\n",
              northwest_row, northwest_column, starting_northeast_column, ending_northeast_column, maximum_square_edge_column_component
            );
          }

          (starting_northeast_column..ending_northeast_column).try_fold(
            count,
            |count, northeast_column| -> anyhow::Result<Count> {
              let starting_northeast_row = northwest_row;
              // NOTE: Subtracting just row gets it to the end of the grid, but
              // to create southeast it also needs to be able to go down from northeast as
              // much as it went right from northwest to northeast.
              let maximum_square_edge_row_component =
                grid.len().saturating_sub(northwest_row).saturating_sub(
                  northeast_column.saturating_sub(northwest_column),
                );
              let ending_northeast_row = starting_northeast_row
                .saturating_add(maximum_square_edge_row_component);

              #[allow(clippy::print_stderr, reason = "temporary")]
              {
                eprintln!(
                  "### Searching for squares in eastern row range {}..{} due to maximum square edge row component {}.\n",
                  starting_northeast_row, ending_northeast_row, maximum_square_edge_row_component
                );
              }

              (starting_northeast_row..ending_northeast_row).try_fold(
                count,
                |count, northeast_row| -> anyhow::Result<Count> {
                  let northeast = Coordinates {
                    row: northeast_row,
                    column: northeast_column,
                  };

                  let northeast_tile = get_tile(northeast)?;
                  if northeast_tile == EMPTY {
                    return Ok(count);
                  }

                  let distance = northwest.eastern_distance(northeast)?;
                  #[allow(clippy::print_stderr, reason = "temporary")]
                  {
                    eprintln!(
                      "#### Checking northeast with northwest: ({}, {}) - ({}, {}) = ({}, {})\n",
                      northeast.row,
                      northeast.column,
                      northwest.row,
                      northwest.column,
                      distance.row,
                      distance.column
                    );
                  }

                  #[allow(clippy::print_stderr, reason = "temporary")]
                  {
                    let square = print::Square {
                      grid: &grid,
                      northwest: Some(northwest),
                      northeast: Some(northeast),
                      southwest: None,
                      southeast: None,
                    };
                    eprintln!("- Potential square:\n  ```txt\n{:>2}  ```\n", square);
                  }

                  // NOTE: There is no limit that would make invalid southeast
                  // impossible so if it is it escapes like so.
                  let Ok(southeast) = northeast.to_south(distance) else {
                    return Ok(count);
                  };
                  #[allow(clippy::print_stderr, reason = "temporary")]
                  {
                    eprintln!("- Southeast is: ({}, {})\n", southeast.row, southeast.column);
                  }
                  let southeast_tile = get_tile(southeast)?;
                  if southeast_tile == EMPTY {
                    return Ok(count);
                  }

                  // NOTE: There is no limit that would make invalid southwest
                  // impossible so if it is it escapes like so.
                  let Ok(southwest) = northwest.to_south(distance) else {
                    return Ok(count);
                  };
                  #[allow(clippy::print_stderr, reason = "temporary")]
                  {
                    eprintln!("- Southwest is: ({}, {})\n", southwest.row, southwest.column);
                  }
                  if matches!(get_tile(southwest), Err(_) | Ok(EMPTY)) {
                    return Ok(count);
                  }

                  #[allow(clippy::print_stderr, reason = "temporary")]
                  {
                    let square = print::Square {
                      grid: &grid,
                      northwest: Some(northwest),
                      northeast: Some(northeast),
                      southwest: Some(southwest),
                      southeast: Some(southeast),
                    };
                    eprintln!("- Square:\n  ```txt\n{:>2}  ```\n", square);
                  }

                  Ok(count.saturating_add(1))
                },
              )
            },
          )
        },
      )
    },
  )
}

fn solve1(input: &str) -> anyhow::Result<Count> {
  let grid = input
    .trim()
    .lines()
    .map(|line| line.trim().chars().collect::<Vec<_>>())
    .collect::<Vec<_>>();

  grid.iter().enumerate().rev().skip(1).rev().try_fold(
    INITIAL,
    |count, (north_row, north_line)| -> anyhow::Result<Count> {
      north_line.iter().enumerate().rev().skip(1).rev().try_fold(
        count,
        |count, (west_column, northwest_tile)| -> anyhow::Result<Count> {
          if *northwest_tile == EMPTY {
            return Ok(count);
          }

          let starting_east_column = west_column.saturating_add(1);
          let maximum_square_edge_length = std::cmp::min(
            north_line.len().saturating_sub(west_column),
            grid.len().saturating_sub(north_row));
          let ending_east_column = starting_east_column
            .saturating_add(maximum_square_edge_length)
            .saturating_sub(1);

          (starting_east_column..ending_east_column).try_fold(
            count,
            |count, east_column| -> anyhow::Result<Count> {
              let northeast_tile =
                north_line.get(east_column).ok_or_else(|| {
                  anyhow::anyhow!("East column {east_column} is out of bounds.")
                })?;
              if *northeast_tile == EMPTY {
                return Ok(count);
              }

              let square_edge_length = east_column.saturating_sub(west_column);
              let south_row = north_row.saturating_add(square_edge_length);
              let south_line = grid.get(south_row).ok_or_else(|| {
                anyhow::anyhow!("South row {south_row}, computed from square edge length {square_edge_length} at north row {north_row}, west column {west_column} and {east_column}, is out of bounds.")
              })?;

              let southwest_tile =
                south_line.get(west_column).ok_or_else(|| {
                  anyhow::anyhow!("West column {west_column} is out of bounds.")
                })?;
              if *southwest_tile == EMPTY {
                return Ok(count);
              }

              let southeast_tile =
                south_line.get(east_column).ok_or_else(|| {
                  anyhow::anyhow!("East column {east_column} is out of bounds.")
                })?;
              if *southeast_tile == EMPTY {
                return Ok(count);
              }

              Ok(count.saturating_add(1))
            },
          )
        },
      )
    },
  )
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

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn solves_example1() {
    assert_eq!(
      solve1(
        r#"
          #...#
          .....
          .....
          .....
          #...#
        "#
      )
      .unwrap(),
      1
    );
    assert_eq!(
      solve1(
        r#"
          .#..#
          .....
          .....
          .#..#
          .....
        "#
      )
      .unwrap(),
      1
    );
    assert_eq!(
      solve1(
        r#"
          #.###
          .##.#
          ##.##
          .#.#.
          .##.#
        "#
      )
      .unwrap(),
      1
    );
    assert_eq!(
      solve1(
        r#"
          #..#
          .##.
          .##.
          #..#
        "#
      )
      .unwrap(),
      2
    );
    assert_eq!(
      solve1(
        r#"
          .##..
          .##.#
          .....
          #.##.
          ..##.
        "#
      )
      .unwrap(),
      2
    );
    assert_eq!(
      solve1(
        r#"
          #.#.#
          .....
          #.#.#
          .....
          #.#.#
        "#
      )
      .unwrap(),
      5
    );
    assert_eq!(
      solve1(
        r#"
          #####
          #####
          #####
          #####
          #####
        "#
      )
      .unwrap(),
      30
    );
  }

  #[test]
  fn solves_example2() {
    assert_eq!(
      solve2(
        r#"
          #...#
          .....
          .....
          .....
          #...#
        "#
      )
      .unwrap(),
      1
    );
    assert_eq!(
      solve2(
        r#"
          .#...
          ....#
          .....
          #....
          ...#.
        "#
      )
      .unwrap(),
      1
    );
    assert_eq!(
      solve2(
        r#"
          ..#..
          .....
          #...#
          .....
          ..#..
        "#
      )
      .unwrap(),
      1
    );
    assert_eq!(
      solve2(
        r#"
          ....#..
          .......
          #......
          .......
          ......#
          .......
          ..#....
        "#
      )
      .unwrap(),
      1
    );
    assert_eq!(
      solve2(
        r#"
          #..#..#
          .......
          .......
          #..#..#
          .......
          .......
          #..#..#
        "#
      )
      .unwrap(),
      6
    );
    assert_eq!(
      solve2(
        r#"
          ..#....
          ....#..
          .#....#
          ...#...
          #....#.
          ..#....
          ....#..
        "#
      )
      .unwrap(),
      6
    );
    assert_eq!(
      solve2(
        r#"
          #.###
          .##.#
          ##.##
          .#.#.
          .##.#
        "#
      )
      .unwrap(),
      5
    );
    assert_eq!(
      solve2(
        r#"
          #######
          #######
          #######
          #######
          #######
          #######
          #######
        "#
      )
      .unwrap(),
      196
    );
  }
}

type Count = usize;
const INITIAL: Count = 0;

type Tile = char;
const EMPTY: Tile = '.';
const TREE: Tile = '#';

type Index = usize;

#[derive(Debug, Copy, Clone)]
struct Coordinates {
  row: Index,
  column: Index,
}

type Measure = i32;

// NOTE: Measured by steps when going in the west-to-east
// direction.
#[derive(Debug, Copy, Clone)]
struct Distance {
  row: Measure,
  column: Measure,
}

impl Coordinates {
  fn eastern_distance(self, east: Coordinates) -> anyhow::Result<Distance> {
    let east_row_measure = TryInto::<Measure>::try_into(east.row)?;
    let self_row_measure = TryInto::<Measure>::try_into(self.row)?;
    let east_column_measure = TryInto::<Measure>::try_into(east.column)?;
    let self_column_measure = TryInto::<Measure>::try_into(self.column)?;

    Ok(Distance {
      row: east_row_measure.saturating_sub(self_row_measure),
      column: east_column_measure.saturating_sub(self_column_measure),
    })
  }

  fn to_south(self, distance: Distance) -> anyhow::Result<Coordinates> {
    let self_row_measure = TryInto::<Measure>::try_into(self.row)?;
    let self_column_measure = TryInto::<Measure>::try_into(self.column)?;

    let row_measure = self_row_measure.saturating_add(distance.column);
    let column_measure = self_column_measure.saturating_sub(distance.row);

    let row = TryInto::<Index>::try_into(row_measure).map_err(|_| {
      anyhow::anyhow!(
        "Translation from ({}, {}) to south via distance ({}, {}) failed. Resulting row ({}, {}) would have been out of bounds.",
        self.row,
        self.column,
        distance.row,
        distance.column,
        row_measure,
        column_measure,
      )
    })?;
    let column = TryInto::<Index>::try_into(column_measure).map_err(|_| {
      anyhow::anyhow!(
        "Translation from ({}, {}) to south via distance ({}, {}) failed. Resulting column ({}, {}) would have been out of bounds.",
        self.row,
        self.column,
        distance.row,
        distance.column,
        row_measure,
        column_measure,
      )
    })?;

    Ok(Coordinates { row, column })
  }
}

#[allow(clippy::print_stderr, reason = "temporary")]
mod print {
  use crate::*;
  use std::fmt::Display;

  pub(crate) struct Square<'a> {
    pub(crate) grid: &'a Vec<Vec<Tile>>,
    pub(crate) northwest: Option<Coordinates>,
    pub(crate) northeast: Option<Coordinates>,
    pub(crate) southwest: Option<Coordinates>,
    pub(crate) southeast: Option<Coordinates>,
  }

  impl<'a> Display for Square<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      let indent = f.width().unwrap_or(0);
      let corners = [
        ("Northwest", &self.northwest),
        ("Northeast", &self.northeast),
        ("Southwest", &self.southwest),
        ("Southeast", &self.southeast),
      ];

      for (name, coordinates) in corners {
        if let Some(coordinates) = coordinates {
          writeln!(
            f,
            "{:indent$}{name}: ({}, {})",
            "", coordinates.row, coordinates.column
          )?;
        }
      }

      for (row, line) in self.grid.iter().enumerate() {
        write!(f, "{:indent$}", "")?;
        for column in 0..line.len() {
          let is_corner = corners
            .iter()
            .filter_map(|(_, coordinate)| **coordinate)
            .any(|coordinate| {
              coordinate.row == row && coordinate.column == column
            });
          write!(f, "{}", if is_corner { TREE } else { EMPTY })?;
        }
        writeln!(f)?;
      }

      Ok(())
    }
  }

  pub(crate) struct Grid<'a>(pub(crate) &'a Vec<Vec<Tile>>);

  impl<'a> Display for Grid<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      for line in self.0.iter() {
        let mut print_line = String::new();
        for tile in line.iter() {
          print_line.push(*tile);
        }
        print_line.push('\n');
        f.pad(&print_line)?;
      }
      Ok(())
    }
  }
}
