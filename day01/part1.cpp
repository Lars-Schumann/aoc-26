#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <print>

int main() {
  // uint64_t num_values = 0;

  std::array<uint64_t, 1000> counts{};

  for (uint64_t id; std::cin >> id;) {
    // num_values++;
    counts.at(id)++;
  }

  // std::println("day 01, part 1: {} num_values", num_values);
  // std::println("counts: {}", counts);

  std::uint64_t most_common_id_a = 0, most_common_id_b = 1,
                most_common_id_c = 2;

  std::uint64_t most_common_id_a_count = counts.at(0),
                most_common_id_b_count = counts.at(1),
                most_common_id_c_count = counts.at(2);

  for (std::size_t current_id = 3; current_id < 1000; current_id++) {
    std::uint64_t current_id_count = counts.at(current_id);
    std::uint64_t min_of_most_common_id_counts =
        std::min({most_common_id_a_count, most_common_id_b_count,
                  most_common_id_c_count});

    if (current_id_count > min_of_most_common_id_counts) {
      if (most_common_id_a_count == min_of_most_common_id_counts) {
        most_common_id_a = current_id;
        most_common_id_a_count = current_id_count;
      } else if (most_common_id_b_count == min_of_most_common_id_counts) {
        most_common_id_b = current_id;
        most_common_id_b_count = current_id_count;
      } else {
        most_common_id_c = current_id;
        most_common_id_c_count = current_id_count;
      }
    }
  }
  // std::println("most_common_id_1: {} [count: {}],"
  //              "most_common_id_2: {} [count: {}],"
  //              "most_common_id_3: {} [count: {}]",
  //              most_common_id_a, most_common_id_a_count, most_common_id_b,
  //              most_common_id_b_count, most_common_id_c,
  //              most_common_id_c_count);

  std::uint64_t result = most_common_id_a * most_common_id_b * most_common_id_c;

  std::println("{}", result);
}
