/// @file
/// Reads the input from stdin and prints both answers to stdout.

#include <iostream>
#include <istream>
#include <iterator>
#include <optional>
#include <sstream>
#include <string>

namespace {

using Error = std::optional<std::string>;

Error solve1(std::istream &input, std::ostream &output);

Error solve2(std::istream &input, std::ostream &output);

} // namespace

#ifndef DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
int main() {
  const std::string text{std::istreambuf_iterator<char>{std::cin},
                         std::istreambuf_iterator<char>{}};

  std::istringstream input1{text};
  if (const auto error = solve1(input1, std::cout)) {
    std::cerr << error.value() << '\n';
    return 1;
  }

  std::cout << ' ';

  std::istringstream input2{text};
  if (const auto error = solve2(input2, std::cout)) {
    std::cerr << error.value() << '\n';
    return 1;
  }

  std::cout << '\n';
  return 0;
}
#endif

namespace {

Error solve1(std::istream &input, std::ostream &output) {
  long long sum{0};
  long long number{0};
  while (input >> number) {
    sum += number;
  }
  output << sum;
  return {};
}

Error solve2(std::istream &input, std::ostream &output) {
  long long count{0};
  long long number{0};
  while (input >> number) {
    ++count;
  }
  output << count;
  return {};
}

} // namespace

#ifdef GRIND_TEST
#include <doctest/doctest.h>

#include <string_view>

namespace {

using Solver = Error (*)(std::istream &, std::ostream &);

void test_succeeds(Solver solve, std::string_view in, std::string_view out);

} // namespace

TEST_CASE("solves example 1") { test_succeeds(solve1, "1 2\n3", "6"); }

TEST_CASE("solves example 2") { test_succeeds(solve2, "1 2\n3", "3"); }

namespace {

void test_succeeds(Solver solve, std::string_view in, std::string_view out) {
  std::istringstream input{std::string{in}};
  std::ostringstream output{};
  const auto answer = solve(input, output);
  CHECK_MESSAGE(!answer, answer.value());
  CHECK(output.str() == out);
}

} // namespace
#endif
