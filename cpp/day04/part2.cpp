#include "../common/harness.hpp"

#include <cstddef>
#include <cstdint>
#include <ranges>
#include <span>
#include <vector>

auto solve(std::span<const uint8_t> input_bytes) -> int64_t {

    std::vector<uint8_t> barcode = {};

    for (uint8_t byte : input_bytes) {
        if (byte != '\n') {
            barcode.push_back(byte);
        }
    }

    for (int64_t period_len : std::views::iota(1, 100'000)) {
        std::vector<uint8_t> chunk_mask{};
        for (int i = 0; i < period_len; i++) {
            chunk_mask.push_back('X');
        }

        bool works = true;

        for (auto chunk : barcode | std::views::chunk(period_len)) {

            for (size_t chunk_index : std::views::indices(chunk.size())) {

                uint8_t chunk_mask_elem = chunk_mask.at(chunk_index);
                uint8_t chunk_elem = chunk[static_cast<long>(chunk_index)];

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
            return period_len;
        }
    }

    throw;
}

int main() { return harness::run<solve>(); }
