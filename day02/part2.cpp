#include "../common/harness.hpp"

#include <algorithm>
#include <array>
#include <cstdint>
#include <ranges>
#include <span>
#include <vector>

// roygbv

auto color_to_num(uint8_t color) -> int64_t {
    switch (color) {
    case 'r':
        return 0;

    case 'o':
        return 1;

    case 'y':
        return 2;
    case 'g':
        return 3;

    case 'b':
        return 4;

    case 'v':
        return 5;

    default:
        std::println(stderr, "unknown color {:?}", static_cast<char>(color));
        std::abort();
    }
}

auto distance_nums(int64_t from, int64_t to) -> int64_t {
    int64_t distance = to - from;

    if (distance <= 0) {
        distance += 6;
    }

    return distance;
}

auto distance_colors(uint8_t from, uint8_t to) -> int64_t {
    int64_t from_num = color_to_num(from);
    int64_t to_num = color_to_num(to);

    int64_t distance = to_num - from_num;

    if (distance <= 0) {
        distance += 6;
    }

    return distance;
}

auto solve(std::span<const uint8_t> input_bytes) -> int64_t {
    std::array<int64_t, 256> counts_wide{};
    std::array<int64_t, 6> counts{};

    for (uint8_t b : input_bytes) {
        counts_wide[b] += 1;
    }

    counts[0] = counts_wide['r'];
    counts[1] = counts_wide['o'];
    counts[2] = counts_wide['y'];
    counts[3] = counts_wide['g'];
    counts[4] = counts_wide['b'];
    counts[5] = counts_wide['v'];

    std::vector<int64_t> occurred_colors{};

    for (int i : std::views::iota(0, 6)) {
        if (counts[static_cast<size_t>(i)] > 0) {
            occurred_colors.push_back(i);
        }
    }

    int64_t sum = 0;

    for (int64_t color : occurred_colors) {
        sum += (counts[static_cast<size_t>(color)] - 1) * 6;
    }

    sum += distance_nums(0, occurred_colors[0]);

    std::reverse(occurred_colors.begin(), occurred_colors.end());

    for (auto pair : occurred_colors | std::views::slide(2)) {
        sum += distance_nums(pair[0], pair[1]);
    }

    return sum;
}

int main() { return harness::run<solve>(); }
