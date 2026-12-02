#include "../common/harness.hpp"

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <ranges>
#include <span>

auto solve(std::span<const std::uint8_t> input_bytes) {
  // uint64_t num_values = 0;

  std::array<uint64_t, 1000> counts{};

  for (auto chunk : input_bytes | std::views::chunk(4)) {
    // num_values++;
    const auto to_digit = [](uint8_t c) -> uint64_t {
      return uint64_t{c} - uint64_t{'0'};
    };
    uint64_t d1 = to_digit(chunk[0]);
    uint64_t d2 = to_digit(chunk[1]);
    uint64_t d3 = to_digit(chunk[2]);
    uint64_t id = 100 * d1 + 10 * d2 + d3;
    counts.at(id)++;
  }

  // std::println("day 01, part 2: {} num_values", num_values);
  // std::println("counts: {}", counts);

  std::uint64_t least_common_id_a = 0, least_common_id_b = 0,
                least_common_id_c = 0;

  std::uint64_t least_common_id_a_count = UINT64_MAX,
                least_common_id_b_count = UINT64_MAX,
                least_common_id_c_count = UINT64_MAX;

  for (std::size_t current_id = 0; current_id < 1000; current_id++) {
    std::uint64_t current_id_count = counts.at(current_id);
    if (current_id_count == 0) {
      continue;
    }
    std::uint64_t max_of_least_common_id_counts =
        std::max({least_common_id_a_count, least_common_id_b_count,
                  least_common_id_c_count});

    if (current_id_count < max_of_least_common_id_counts) {
      if (least_common_id_a_count == max_of_least_common_id_counts) {
        least_common_id_a = current_id;
        least_common_id_a_count = current_id_count;
      } else if (least_common_id_b_count == max_of_least_common_id_counts) {
        least_common_id_b = current_id;
        least_common_id_b_count = current_id_count;
      } else {
        least_common_id_c = current_id;
        least_common_id_c_count = current_id_count;
      }
    }
  }
  // std::println("least_common_id_a: {} [count: {}],"
  //              "least_common_id_b: {} [count: {}],"
  //              "least_common_id_c: {} [count: {}]",
  //              least_common_id_a, least_common_id_a_count, least_common_id_b,
  //              least_common_id_b_count, least_common_id_c,
  //              least_common_id_c_count);

  std::uint64_t result =
      least_common_id_a * least_common_id_b * least_common_id_c;

  return result;
}

int main() { return harness::run<solve>(); }
