#pragma once

#include <cstdint>
#include <iostream>
#include <iterator>
#include <print>
#include <source_location>
#include <span>
#include <string>

#ifdef BENCH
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
  ankerl::nanobench::Bench()
      .title(loc.file_name())
      .unit("solve")
      .warmup(1000)
      .run("solve", [&] {
        ankerl::nanobench::doNotOptimizeAway(input);
        ankerl::nanobench::doNotOptimizeAway(Solve(input));
      });
#endif
  return 0;
}

} // namespace harness
