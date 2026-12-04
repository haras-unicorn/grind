# Development

The repository is a Nix flake built on
[haraspkgs](https://github.com/haras-unicorn/haraspkgs). Its dev shell has the
toolchain of every language, the language servers and the `dev` command.

```console
nix develop
```

With direnv, the shell loads when you enter the directory.

## Commands

| Command             | What it does                                     |
| ------------------- | ------------------------------------------------ |
| `dev new`           | Copies a template of a language.                 |
| `dev judge`         | Runs `oj`, the online judge tools.               |
| `dev run`           | Builds one problem and runs it on stdin.         |
| `dev check`         | Runs every check: lints, types, tests, spelling. |
| `dev check-problem` | Runs the same checks for one problem only.       |
| `dev format`        | Formats the whole repository.                    |
| `dev docs`          | Builds this book.                                |
| `nix flake check`   | Runs the checks in the Nix sandbox, like CI.     |

## Packages

Every problem is a package of its own, named after the problem, with one binary
of the same name. The Rust binaries are static and linked with musl on Linux.
Because the package has only the name of the problem, a problem name can exist
in one language only, and `dev new` refuses a name that is already taken.

```console
nix build .#aoc-2024-day-01
./result/bin/aoc-2024-day-01 < input.txt
nix run .#aoc-2024-day-01 < input.txt
```

The packages `grind-rust-toolchain` and `grind-rust-vendor` are not solutions.
The dev shell takes the Rust toolchain and the vendored crates from them, so it
and the Nix build agree.

## Documentation

This book is built by Nix and published to GitHub Pages by the docs workflow on
every push to `main`. The repository's Pages source has to be set to GitHub
Actions for that to work.

## Generated files

The dev shell writes `.gitignore`, `.gitattributes`, `.envrc`, `LICENSE.md`,
`CODE_OF_CONDUCT.md` and the GitHub workflows when it starts. They are committed
so tools that run before the shell can read them, but the source of truth is
`src/nix/dev/shell`. Edit that and not the files.
