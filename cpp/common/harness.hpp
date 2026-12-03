#pragma once

#include <cstdint>
#include <iostream>
#include <iterator>
#include <print>
#include <source_location>
#include <span>
#include <string>

#ifdef BENCH
#include <algorithm>
#include <chrono>
#include <utility>
#define ANKERL_NANOBENCH_IMPLEMENT
#include <nanobench.h>
#endif

namespace harness {

template <auto Solve>
int run([[maybe_unused]] std::source_location loc =
            std::source_location::current()) {
  const std::string buffer{std::istreambuf_iterator<char>(std::cin), {}};
  const std::span<const std::uint8_t> input{
      reinterpret_cast<const std::uint8_t *>(buffer.data()), buffer.size()};

#ifndef BENCH
  std::println("{}", Solve(input));
#else
  std::println("result: {}", Solve(input));

  using clock = std::chrono::steady_clock;
  auto fastest = clock::duration::max();
  for (int i = 0; i < 10; ++i) {
    const auto start = clock::now();
    ankerl::nanobench::doNotOptimizeAway(Solve(input));
    fastest = std::min(fastest, clock::now() - start);
  }
  using namespace std::chrono_literals;
  const auto [unit, unit_name] =
      fastest < 1us   ? std::pair{std::chrono::duration<double>{1ns}, "ns"}
      : fastest < 1ms ? std::pair{std::chrono::duration<double>{1us}, "us"}
      : fastest < 1s  ? std::pair{std::chrono::duration<double>{1ms}, "ms"}
                      : std::pair{std::chrono::duration<double>{1s}, "s"};

  ankerl::nanobench::Bench()
      .title(loc.file_name())
      .unit("solve")
      .timeUnit(unit, unit_name)
      .warmup(1000)
      .run("solve", [&] {
        ankerl::nanobench::doNotOptimizeAway(input);
        ankerl::nanobench::doNotOptimizeAway(Solve(input));
      });
#endif
  return 0;
}

} // namespace harness
