#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <print>
#include <string>

int main() {
  std::string line;
  int lines = 0;

  std::uint64_t counts[1000]{};

  while (std::getline(std::cin, line)) {
    lines++;
    int index = std::stoi(line);
    counts[index]++;
  }

  std::println("day 01, part 1: {} lines", lines);
  std::println("counts: {}", counts);

  std::uint64_t least_common_id_a = 0, least_common_id_b = 0,
                least_common_id_c = 0;

  std::uint64_t least_common_id_a_count = 10000000,
                least_common_id_b_count = 10000000,
                least_common_id_c_count = 10000000;

  for (std::size_t current_id = 3; current_id < 1000; current_id++) {
    std::uint64_t current_id_count = counts[current_id];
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
  std::println("least_common_id_a: {} [count: {}],"
               "least_common_id_b: {} [count: {}],"
               "least_common_id_c: {} [count: {}]",
               least_common_id_a, least_common_id_a_count, least_common_id_b,
               least_common_id_b_count, least_common_id_c,
               least_common_id_c_count);

  std::uint64_t result =
      least_common_id_a * least_common_id_b * least_common_id_c;

  std::println("result: {}", result);
}
