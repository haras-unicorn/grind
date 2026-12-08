# Solving a problem

Start from a template of the language, which is the language, then the mode of
the template, then the name:

```console
dev new rust aoc aoc-2025-day-11
dev new python judge atcoder-abc-001-a
dev new cpp default interview-lru-cache
```

The modes are:

| Mode      | For                         | What it has                                                   |
| --------- | --------------------------- | ------------------------------------------------------------- |
| `default` | Any other small problem     | One `solve`, the answer on stdout.                            |
| `aoc`     | Advent of Code              | `solve1` and `solve2`, both answers on one line.              |
| `judge`   | Problems on an online judge | One `solve`, the answer and a newline, and nothing but `std`. |

The name is in kebab case. It can exist in one language only, because the Nix
package of a problem is named after it alone. To solve the same problem in two
languages, give the names a suffix, like `leetcode-0001-two-sum-cpp`.

Then write the solution in the copied file, and the problem statement or a link
to it in the `README.md` next to it.

## Online judges

`dev judge` makes and tests the problems of online judges, with
[`oj`](https://github.com/online-judge-tools/oj) doing the work. For now it
knows [Library Checker](https://judge.yosupo.jp), which publishes all of its
tests:

```console
dev judge new rust library-checker aho-corasick
dev judge test rust library-checker aho-corasick
```

`new` makes the problem `library-checker-aho-corasick` from the `judge` template
of the language, writes the link to the problem in its `README.md`, and
downloads all the tests of the problem into its `test` directory. Commit them
like the inputs of Advent of Code, but look at their size first: a problem can
have tens of megabytes of them.

`test` builds the solution with optimizations, as a judge does, and runs it on
every test, in as many jobs as there are cores. The overflow checks of Rust stay
on. It does not stop at the first failure, because `oj` has no option for that.
It also compares the output exactly, so a problem that accepts more than one
answer can fail a test that a judge would accept.

Anything else goes to `oj` as it is, like `dev judge download` for another
judge. `dev judge login <url>` and `dev judge submit` need a login, and `oj`
keeps the session in its own directory in your home.

## Running one problem

The input comes from stdin and the answer goes to stdout, like on a judge:

```console
dev run rust aoc-2025-day-11 < input.txt
dev run python leetcode-0001-two-sum < input.txt
dev run cpp leetcode-0002-add-two-numbers < input.txt
```

It builds the debug build, which has the overflow checks of Rust, and runs it
without Nix. The build output goes to stderr, so `> answer.txt` holds only the
answer. The C++ build goes into `build`, the directory of the editor.

## Checking one problem

`dev check` checks the whole repository. To check only the problem you are
working on, name it:

```console
dev check-problem rust aoc-2025-day-11
dev check-problem python leetcode-0001-two-sum
dev check-problem cpp leetcode-0002-add-two-numbers
```

It runs the lint, type, test and spelling steps for that problem: clippy and
`cargo test` for Rust, ruff, basedpyright and pytest for Python, and a CMake
build with ctest and the sanitizers for C++. It does not check the formatting;
`dev format` does that for everything.

## Rust

The solution is a binary crate in the Cargo workspace. Add its dependencies to
`[workspace.dependencies]` in the root `Cargo.toml` first, and lock them.

```console
cargo run -p aoc-2025-day-11 < input.txt
cargo test -p aoc-2025-day-11
```

## Python

The solution is a script on the standard library. The tests are functions named
`test_*` that pytest finds in every file.

```console
python src/python/leetcode-0001-two-sum/main.py < input.txt
python -m pytest src/python/leetcode-0001-two-sum
```

## C++

The solution is a C++23 source file on the standard library. CMake builds two
binaries from it: the solution, and a test binary that defines `GRIND_TEST` and
compiles the [doctest](https://github.com/doctest/doctest) cases at the bottom
of the file with the address and undefined behavior sanitizers. The tests are
behind `#ifdef GRIND_TEST`, so the file can be submitted as it is.

The test binary also defines `DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN`, which gives
it a `main` from doctest, so the `main` of the solution is behind
`#ifndef DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN`. CMake also has a third target per
problem, `<problem>-editor`, that defines only `GRIND_TEST`. It is never built.
It exists so that clangd, which uses the first compile command of a file, sees
the tests and the `main` together.

```console
cmake -B build -G Ninja
cmake --build build
./build/leetcode-0002-add-two-numbers < input.txt
ctest --test-dir build
```

CMake finds new problems by itself on the next build.

The dev shell runs the configure step when it starts, because the editor's
language server (clangd) reads `build/compile_commands.json` and cannot find the
standard library headers without it. After `dev new cpp`, build once or enter
the shell again so the new problem is in it. `dev check-problem` builds in
`build/check`, which clangd does not read.
