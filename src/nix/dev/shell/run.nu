# Builds one solution in its debug build and runs it, with the input from stdin
# and the answer on stdout, like on a judge. The build output goes to stderr, so
# it does not end up in the answer.
def main [
  language: string # The language of the solution, like rust, python or cpp.
  name: string # The name of the problem, like aoc-2025-day-11.
] {
  let languages = $env.GRIND_TEMPLATES | from json
  let known = $languages | columns

  if $language not-in $known {
    let expected = $known | str join ", "
    error make { msg: $"unknown language ($language), expected one of: ($expected)" }
  }

  let problem = $languages | get $language | get target | path join $name

  if not ($problem | path exists) {
    error make { msg: $"($problem) does not exist" }
  }

  match $language {
    "rust" => { execute "cargo" ["run" "--quiet" "--package" $name] }
    "python" => { execute "python" ["-I" ($problem | path join "main.py")] }
    "cpp" => { run-cpp $name }
  }
}

# Cmake finds new problems when it configures, so this always configures first.
def run-cpp [name: string] {
  let build = $env.GRIND_BUILD

  quietly "cmake" ["-S" "." "-B" $build "-G" "Ninja"]
  quietly "cmake" ["--build" $build "--target" $name]

  execute ($build | path join $name) []
}

# Runs the solution with the stdin of the script, and leaves with its exit code.
def execute [program: string, arguments: list<string>] {
  ^$program ...$arguments

  if $env.LAST_EXIT_CODE != 0 {
    exit $env.LAST_EXIT_CODE
  }
}

# Runs a build step that prints on stdout, which would get into the answer, so
# its output goes to stderr and, when it succeeds, only its warnings are shown.
def quietly [program: string, arguments: list<string>] {
  let result = ^$program ...$arguments | complete

  if $result.exit_code != 0 {
    print --stderr $result.stdout
    print --stderr $result.stderr
    error make { msg: $"($program) failed with exit code ($result.exit_code)" }
  }

  print --stderr $result.stderr
}
