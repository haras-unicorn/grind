//! Aho-Corasick.

use std::fmt::Write as _;
use std::io::{BufRead, Write};

#[allow(
  clippy::print_stdout,
  reason = "the answer of the problem goes to stdout"
)]
fn main() -> anyhow::Result<()> {
  solve(std::io::stdin().lock(), std::io::stdout().lock())?;

  Ok(())
}

fn solve(input: impl BufRead, mut output: impl Write) -> anyhow::Result<()> {
  let mut lines = input.lines();
  let word_count = lines
    .next()
    .ok_or_else(|| anyhow::anyhow!("Input is empty."))??
    .parse::<usize>()?;
  let last_word_index = word_count.saturating_sub(1);

  let root_index: usize = 0;
  let root = Trie {
    length: 0,
    char_index: usize::MAX,
    suffix_index: 0,
    parent_index: 0,
    next_indices: vec![None; 26],
  };
  let mut index = 1;
  let mut tries = Vec::with_capacity(word_count.saturating_mul(4));
  tries.push(root);

  let mut trie_output = String::new();
  let mut words_output = String::new();
  for (word_index, word) in lines.enumerate() {
    let word = word?;
    let word = word.trim();
    // #[allow(clippy::dbg_macro, reason = "Temporary debugging.")]
    // {
    //   dbg!("WORD", word);
    // }
    let mut parent_index = root_index;
    for (length, char) in word
      .chars()
      .enumerate()
      .map(|(index, char)| (index.saturating_add(1), char))
    {
      let char_index = char_to_index(char)?;
      // #[allow(clippy::dbg_macro, reason = "Temporary debugging.")]
      // {
      //   dbg!("CHAR", char, char_index);
      // }
      if let Some(next_index) = tries
        .get(parent_index)
        .and_then(|parent| parent.next_indices.get(char_index).cloned())
        .flatten()
      {
        parent_index = next_index;
        continue;
      }

      let trie = Trie {
        length,
        next_indices: vec![None; 26],
        suffix_index: usize::MAX,
        parent_index,
        char_index,
      };

      *tries
        .get_mut(parent_index)
        .ok_or_else(|| anyhow::anyhow!("Parent {parent_index} not found."))?
        .next_indices
        .get_mut(char_index)
        .ok_or_else(|| {
          anyhow::anyhow!("Char index {char_index} not found.")
        })? = Some(index);
      tries.push(trie);
      parent_index = index;
      index = index.saturating_add(1);
    }

    if word_index == last_word_index {
      write!(words_output, "{}", parent_index)?;
    } else {
      write!(words_output, "{} ", parent_index)?;
    }
  }

  for trie_index in 1..tries.len() {
    let (parent_index, char_index, length) = {
      let trie = tries
        .get(trie_index)
        .ok_or_else(|| anyhow::anyhow!("{trie_index} not found."))?;
      (trie.parent_index, trie.char_index, trie.length)
    };

    let mut suffix_index = None;
    let mut parent_suffix_index = tries
      .get(parent_index)
      .map(|parent| parent.suffix_index)
      .ok_or_else(|| anyhow::anyhow!("Parent {parent_index} not found."))?;
    while let Some(some_parent_suffix) = tries.get(parent_suffix_index) {
      // #[allow(clippy::dbg_macro, reason = "Temporary debugging.")]
      // {
      //   dbg!("SUFFIX", parent_suffix_index);
      // }
      if let Some(next_suffix) = some_parent_suffix
        .next_indices
        .get(char_index)
        .cloned()
        .flatten()
        && next_suffix != trie_index
        && some_parent_suffix.length < length.saturating_sub(1)
      {
        suffix_index = Some(next_suffix);
        break;
      }
      if parent_suffix_index == root_index {
        suffix_index = Some(root_index);
        break;
      }
      parent_suffix_index = some_parent_suffix.suffix_index;
    }
    let suffix_index = suffix_index
      .ok_or_else(|| anyhow::anyhow!("Suffix of trie {index} not found."))?;
    writeln!(trie_output, "{} {}", parent_index, suffix_index)?;
    // #[allow(clippy::dbg_macro, reason = "Temporary debugging.")]
    // {
    //   dbg!("TRIE", index, parent_index, suffix_index);
    // }

    tries
      .get_mut(trie_index)
      .ok_or_else(|| anyhow::anyhow!("{trie_index} not found."))?
      .suffix_index = suffix_index;
  }

  writeln!(output, "{}", index)?;
  write!(output, "{}", trie_output)?;
  write!(output, "{}", words_output)?;

  Ok(())
}

fn char_to_index(char: char) -> anyhow::Result<usize> {
  Ok(
    TryInto::<usize>::try_into(char)?
      .saturating_sub(TryInto::<usize>::try_into('a')?),
  )
}

#[derive(Debug)]
struct Trie {
  length: usize,
  char_index: usize,
  parent_index: usize,
  suffix_index: usize,
  next_indices: Vec<Option<usize>>,
}

#[cfg(test)]
mod tests {
  fn solve(input: &str) -> String {
    let mut output = Vec::new();
    crate::solve(input.trim().as_bytes(), &mut output).unwrap();
    String::from_utf8(output).unwrap()
  }

  fn format(text: &str) -> String {
    text
      .lines()
      .map(|line| line.trim())
      .collect::<Vec<_>>()
      .as_slice()
      .join("\n")
      .trim()
      .to_string()
  }

  #[test]
  fn solves_sample1() {
    assert_eq!(
      solve(
        r#"
          4
          b
          a
          c
          a
        "#
      ),
      format(
        r#"
          4
          0 0
          0 0
          0 0
          1 2 3 2
        "#
      )
    );
  }

  #[test]
  fn solves_sample2() {
    assert_eq!(
      solve(
        r#"
          3
          b
          a
          ab
        "#
      ),
      format(
        r#"
          4
          0 0
          0 0
          2 1
          1 2 3
        "#
      )
    );
  }

  #[test]
  fn solves_sample3() {
    assert_eq!(
      solve(
        // spellchecker: disable
        r#"
          1
          abcabcaba
        "# // spellchecker: enable
      ),
      format(
        r#"
          10
          0 0
          1 0
          2 0
          3 1
          4 2
          5 3
          6 4
          7 5
          8 1
          9
        "#
      )
    );
  }

  // The vertices are numbered by the first word that makes them, then by
  // prefix length. That is not level order: `ab` is 2 and `c` is 3.
  #[test]
  fn numbers_vertices_by_word_and_not_by_depth() {
    assert_eq!(
      solve(
        // spellchecker: disable
        r#"
          3
          ab
          c
          ad
        "# // spellchecker: enable
      ),
      format(
        r#"
          5
          0 0
          1 0
          0 0
          1 0
          2 3 4
        "#
      )
    );
  }

  // A word that is a prefix of an earlier word has no vertex of its own.
  #[test]
  fn finds_word_that_is_prefix_of_earlier_word() {
    assert_eq!(
      solve(
        // spellchecker: disable
        r#"
          2
          ab
          a
        "# // spellchecker: enable
      ),
      format(
        r#"
          3
          0 0
          1 0
          2 1
        "#
      )
    );
  }

  // `aab` and `bac` have parents that end
  // in the same letter, and the trie must have 7 vertices and not more.
  #[test]
  fn does_not_invent_prefixes() {
    assert_eq!(
      solve(
        // spellchecker: disable
        r#"
          2
          aab
          bac
        "# // spellchecker: enable
      ),
      format(
        r#"
          7
          0 0
          1 1
          2 4
          0 0
          4 1
          5 0
          3 6
        "#
      )
    );
  }

  // Numbering here is the same in level order, so this one only checks the
  // hops: the link of the second is first, one hop after its parent's link.
  #[test]
  fn hops_to_shorter_suffixes() {
    assert_eq!(
      solve(
        // spellchecker: disable
        r#"
          2
          ab
          aaab
        "# // spellchecker: enable
      ),
      format(
        r#"
          6
          0 0
          1 0
          1 1
          3 3
          4 2
          2 5
        "#
      )
    );
  }

  // The link of the first word is the second word, which only the second word makes.
  // The link has to be the largest suffix in the whole trie and not in
  // the part built so far.
  #[test]
  fn links_to_vertex_that_a_later_word_makes() {
    assert_eq!(
      solve(
        // spellchecker: disable
        r#"
          2
          aaab
          ab
        "# // spellchecker: enable
      ),
      format(
        r#"
          6
          0 0
          1 1
          2 2
          3 5
          1 0
          4 5
        "#
      )
    );
  }
}
