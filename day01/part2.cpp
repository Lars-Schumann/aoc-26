#include "../common/harness.hpp"

#include <array>
#include <cstddef>
#include <cstdint>
#include <ranges>
#include <span>

auto solve(std::span<const std::uint8_t> input_bytes) {
  std::array<uint64_t, 1000> counts{};

  for (auto chunk : input_bytes | std::views::chunk(4)) {
    const auto to_digit = [](uint8_t c) -> uint64_t {
      return uint64_t{c} - uint64_t{'0'};
    };
    uint64_t d1 = to_digit(chunk[0]);
    uint64_t d2 = to_digit(chunk[1]);
    uint64_t d3 = to_digit(chunk[2]);
    uint64_t id = 100 * d1 + 10 * d2 + d3;
    counts.at(id)++;
  }

  // these need to be in sync and counts are sorted (descending)
  std::array<uint64_t, 3> min_ids = {UINT64_MAX, UINT64_MAX, UINT64_MAX};
  std::array<uint64_t, 3> min_ids_counts = {UINT64_MAX, UINT64_MAX, UINT64_MAX};

  for (std::size_t current_id = 0; current_id < 1000; current_id++) {
    std::uint64_t current_id_count = counts.at(current_id);
    if (current_id_count == 0) {
      continue;
    }

    if (current_id_count > min_ids_counts[0]) {
      continue;
    }

    if (current_id_count < min_ids_counts[2]) {
      min_ids[0] = min_ids[1];
      min_ids_counts[0] = min_ids_counts[1];

      min_ids[1] = min_ids[2];
      min_ids_counts[1] = min_ids_counts[2];

      min_ids[2] = current_id;
      min_ids_counts[2] = current_id_count;
      continue;
    }

    if (current_id_count < min_ids_counts[1]) {
      min_ids[0] = min_ids[1];
      min_ids_counts[0] = min_ids_counts[1];

      min_ids[1] = current_id;
      min_ids_counts[1] = current_id_count;
      continue;
    }

    min_ids[0] = current_id;
    min_ids_counts[0] = current_id_count;
  }

  std::uint64_t result = min_ids[0] * min_ids[1] * min_ids[2];

  return result;
}

int main() { return harness::run<solve>(); }
