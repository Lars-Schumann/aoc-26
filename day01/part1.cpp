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

  std::uint64_t most_common_id_a = 0, most_common_id_b = 1,
                most_common_id_c = 2;

  std::uint64_t most_common_id_a_count = counts[0],
                most_common_id_b_count = counts[1],
                most_common_id_c_count = counts[2];

  for (std::size_t current_id = 3; current_id < 1000; current_id++) {
    std::uint64_t current_id_count = counts[current_id];
    std::uint64_t min_of_most_common_id_counts =
        std::min({most_common_id_a_count, most_common_id_b_count,
                  most_common_id_c_count});

    if (current_id_count > min_of_most_common_id_counts) {
      if (most_common_id_a_count == min_of_most_common_id_counts) {
        most_common_id_a = current_id;
        most_common_id_a_count = current_id_count;
      } else if (counts[most_common_id_b] == min_of_most_common_id_counts) {
        most_common_id_b = current_id;
        most_common_id_b_count = current_id_count;
      } else {
        most_common_id_c = current_id;
        most_common_id_c_count = current_id_count;
      }
    }
  }
  std::println("most_common_id_1: {} [count: {}],"
               "most_common_id_2: {} [count: {}],"
               "most_common_id_3: {} [count: {}]",
               most_common_id_a, most_common_id_a_count, most_common_id_b,
               most_common_id_b_count, most_common_id_c,
               most_common_id_c_count);

  std::uint64_t result = most_common_id_a * most_common_id_b * most_common_id_c;

  std::println("result: {}", result);
}
