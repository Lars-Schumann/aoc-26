#include "../common/harness.hpp"

#include <algorithm>
#include <cstdint>
#include <print>
#include <ranges>
#include <span>
#include <vector>

auto is_tree(std::vector<bool> grid, int64_t grid_width, int64_t grid_height,
             int64_t space_width, int64_t space_height) -> bool {
    if (space_width >= grid_width || space_height >= grid_height) {
        return false;
    }

    return grid.at(
        static_cast<size_t>(space_width + space_height * grid_width));
}

auto solve(std::span<const uint8_t> input_bytes) -> int64_t {
    std::vector<bool> grid{};

    int64_t grid_width = 0;
    bool found_width = false;

    for (uint8_t space : input_bytes) {
        if (!found_width) {
            if (space != '\n') {
                grid_width++;
            } else {
                found_width = true;
            }
        }
        switch (space) {
        case '#':
            grid.push_back(true);
            break;
        case '.':
            grid.push_back(false);
        default:
        }
    }

    const int64_t grid_height = static_cast<int64_t>(grid.size()) / grid_width;

    std::println("width: {}, height: {}, grid: {}", grid_width, grid_height,
                 grid);

    int64_t counter = 0;

    for (int64_t space_width : std::views::iota(0, grid_width)) {
        for (int64_t space_height : std::views::iota(0, grid_height)) {
            for (int64_t square_len :
                 std::views::iota(1, std::min(grid_width, grid_height))) {
                for (int64_t rotation : std::views::iota(0, square_len)) {
                    if (is_tree(grid, grid_width, grid_height,
                                space_width + rotation, space_height) &&
                        is_tree(grid, grid_width, grid_height,
                                space_width + square_len,
                                space_height + rotation) &&
                        is_tree(grid, grid_width, grid_height, space_width,
                                space_height + square_len - rotation) &&
                        is_tree(grid, grid_width, grid_height,
                                space_width + square_len - rotation,
                                space_height + square_len)) {
                        counter++;
                    }
                }
            }
        }
    }

    return counter;
}

int main() { return harness::run<solve>(); }
