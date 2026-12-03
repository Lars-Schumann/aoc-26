#include "../common/harness.hpp"

#include <cstdint>
#include <span>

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
        throw "unknown color";
    }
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
    int64_t sum = 0;
    uint8_t current = 'r';

    for (uint8_t next : input_bytes) {
        sum += distance_colors(current, next);
        current = next;
    }

    return sum;
}

int main() { return harness::run<solve>(); }
