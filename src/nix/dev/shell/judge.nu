# Wraps oj, the online judge tools, for the judges in GRIND_JUDGES. `new` and
# `test` are the wrapper's own, and everything else goes to oj as it is, like
# `dev judge login <url>`.
def --wrapped main [...arguments: string] {
  execute "oj" $arguments
}

# Makes a problem from the judge template and downloads its tests, like
# `dev judge new rust library-checker aho-corasick`.
def "main new" [
  language: string # The language of the solution, like rust, python or cpp.
  site: string # The judge the problem is on, like library-checker.
  name: string # The name of the problem in kebab case, like aho-corasick.
] {
  let url = problem-url $site $name
  let problem = problem-name $site $name

  execute $env.GRIND_NEW [$language "judge" $problem]

  let directory = tests-directory $language $problem
  let readme = $directory | path dirname | path join README.md
  $"\n<($url)>\n" | save --append $readme

  ^oj download --system --directory $directory $url

  if $env.LAST_EXIT_CODE != 0 {
    print --stderr $"($problem) was created without its tests, download them with: dev judge download --system --directory ($directory) ($url)"
    exit $env.LAST_EXIT_CODE
  }
}

# Builds a solution the way a judge would run it and tests it on the downloaded
# tests, in as many jobs as there are cores, like
# `dev judge test rust library-checker aho-corasick`.
def "main test" [
  language: string # The language of the solution, like rust, python or cpp.
  site: string # The judge the problem is on, like library-checker.
  name: string # The name of the problem in kebab case, like aho-corasick.
] {
  let problem = problem-name $site $name
  let directory = tests-directory $language $problem

  if not ($directory | path exists) {
    error make { msg: $"($directory) does not exist, make the problem with `dev judge new` or download its tests with `dev judge download` first" }
  }

  let command = build $language $problem
  let jobs = sys cpu | length

  execute "oj" ["test" "--directory" $directory "--command" $command "--jobs" ($jobs | into string)]
}

# The name of the problem in the repository, which is the same for every
# language and has the judge in it, so problems of two judges do not clash.
def problem-name [site: string, name: string] {
  judge-of $site | ignore

  $"($site)-($name)"
}

# The url of the problem on the judge, which has its own way of writing names.
def problem-url [site: string, name: string] {
  let judge = judge-of $site
  let slug = $name | str replace --all "-" $judge.separator

  $"($judge.problem)/($slug)"
}

def judge-of [site: string] {
  let judges = $env.GRIND_JUDGES | from json
  let known = $judges | columns

  if $site not-in $known {
    let expected = $known | str join ", "
    error make { msg: $"unknown judge ($site), expected one of: ($expected)" }
  }

  $judges | get $site
}

def tests-directory [language: string, problem: string] {
  let templates = $env.GRIND_TEMPLATES | from json
  let known = $templates | columns

  if $language not-in $known {
    let expected = $known | str join ", "
    error make { msg: $"unknown language ($language), expected one of: ($expected)" }
  }

  $templates | get $language | get target | path join $problem "test"
}

# Builds the solution with optimizations, because the tests of a judge are big,
# and gives the command that runs it.
def build [language: string, problem: string] {
  let templates = $env.GRIND_TEMPLATES | from json

  match $language {
    "rust" => {
      # NOTE: the overflow checks of the debug build stay on, because a wrong
      # answer from a wrapped number is worse than a slower solution
      with-env { CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS: "true" } {
        execute "cargo" ["build" "--release" "--package" $problem]
      }

      $"target/release/($problem)"
    }
    "python" => {
      $"python -I ($templates.python.target)/($problem)/main.py"
    }
    "cpp" => {
      let build = $env.GRIND_JUDGE_BUILD

      execute "cmake" ["-S" "." "-B" $build "-G" "Ninja" "-DCMAKE_BUILD_TYPE=Release" "-DGRIND_TESTS=OFF"]
      execute "cmake" ["--build" $build "--target" $problem]

      $"($build)/($problem)"
    }
  }
}

# Runs a program with the stdin of the script, and leaves with its exit code.
def execute [program: string, arguments: list<string>] {
  ^$program ...$arguments

  if $env.LAST_EXIT_CODE != 0 {
    exit $env.LAST_EXIT_CODE
  }
}
