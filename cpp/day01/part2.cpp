#include "../common/harness.hpp"

#include <array>
#include <cstdint>
#include <ranges>
#include <span>

auto solve(std::span<const uint8_t> input_bytes) {
    std::array<uint64_t, 1000> counts{};

    for (auto chunk : input_bytes | std::views::chunk(4)) {
        const auto to_digit = [](uint8_t c) -> uint64_t {
            return uint64_t{c} - uint64_t{'0'};
        };
        const uint64_t d1 = to_digit(chunk[0]);
        const uint64_t d2 = to_digit(chunk[1]);
        const uint64_t d3 = to_digit(chunk[2]);
        const uint64_t id = 100 * d1 + 10 * d2 + d3;
        counts.at(id)++;
    }

    // these need to be in sync and counts are sorted (descending)
    std::array<uint64_t, 3> min_ids = {UINT64_MAX, UINT64_MAX, UINT64_MAX};
    std::array<uint64_t, 3> min_ids_counts = {UINT64_MAX, UINT64_MAX,
                                              UINT64_MAX};

    for (auto [_current_id, current_id_count] :
         counts | std::views::enumerate) {
        const uint64_t current_id = static_cast<uint64_t>(_current_id);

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

    const uint64_t result = min_ids[0] * min_ids[1] * min_ids[2];

    return result;
}

int main() { return harness::run<solve>(); }
