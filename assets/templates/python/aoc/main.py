"""Reads the input from stdin and prints both answers to stdout."""

import sys


def main() -> None:
  text = sys.stdin.read()
  print(solve1(text), solve2(text))


def solve1(text: str) -> int:
  return sum(int(word) for word in text.split())


def solve2(text: str) -> int:
  return len(text.split())


if __name__ == "__main__":
  main()


def test_solves_example1() -> None:
  assert solve1("1 2\n3\n") == 6


def test_solves_example2() -> None:
  assert solve2("1 2\n3\n") == 3
