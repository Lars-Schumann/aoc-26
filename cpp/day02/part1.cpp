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

auto solve(std::span<const uint8_t> input_bytes) -> int64_t {
    int64_t sum = 0;
    int64_t current_num = color_to_num('r');

    for (uint8_t next_color : input_bytes) {
        int64_t next_num = color_to_num(next_color);
        sum += distance_nums(current_num, next_num);
        current_num = next_num;
    }

    return sum;
}

int main() { return harness::run<solve>(); }
