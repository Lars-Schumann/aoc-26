#include "../common/harness.hpp"

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <print>
#include <ranges>
#include <span>
#include <vector>

// r o y g b v

auto period_creates_barcode_up_to_len(std::vector<uint8_t> &period,
                                      std::vector<uint8_t> &barcode)
    -> int64_t {
    int64_t matching_len = 0;

    size_t period_len = period.size();
    size_t period_index = 0;

    for (uint8_t color : barcode) {
        if (color == '?' || color == period.at(period_index)) {
            period_index = (period_index + 1) % period_len;
            matching_len += 1;
        } else {
            return matching_len;
        }
    }
    return matching_len;
}

auto solve(std::span<const uint8_t> input_bytes) -> int64_t {

    std::vector<uint8_t> barcode = {};

    for (uint8_t byte : input_bytes) {
        if (byte != '\n') {
            barcode.push_back(byte);
        }
    }

    // std::println("barcode: {}", barcode);

    for (int64_t period_len : std::views::iota(1, 100'000)) {
        std::vector<uint8_t> chunk_mask{};
        for (int i = 0; i < period_len; i++) {
            chunk_mask.push_back('X');
        }

        // println("initial chunk_mask: {}", chunk_mask);

        bool works = true;

        for (auto chunk : barcode | std::views::chunk(period_len)) {

            // println("chunk_mask: {}", chunk_mask);

            for (size_t chunk_index : std::views::indices(chunk.size())) {

                uint8_t chunk_mask_elem = chunk_mask.at(chunk_index);
                uint8_t chunk_elem = chunk[chunk_index];

                if (chunk_elem == '?') {
                    continue;
                }
                if (chunk_mask_elem == 'X') {
                    chunk_mask.at(chunk_index) = chunk_elem;
                } else if (chunk_mask_elem != chunk_elem) {
                    works = false;
                    goto outer;
                }
            }
        }
    outer:;

        if (works) {
            // std::println("mask that worked: {}",
            //              std::string(chunk_mask.begin(), chunk_mask.end()));
            return period_len;
        }
    }

    return INT64_MAX;
}

int main() { return harness::run<solve>(); }
