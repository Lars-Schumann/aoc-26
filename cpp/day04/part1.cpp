#include "../common/harness.hpp"

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <ranges>
#include <span>
#include <vector>

// r o y g b v

auto period_creates_barcode_up_to_len(std::vector<uint8_t> &period,
                                      std::vector<uint8_t> &barcode) -> bool {
    size_t period_len = period.size();
    size_t period_index = 0;

    for (uint8_t color : barcode) {
        if (color == '?' || color == period.at(period_index)) {
            period_index = (period_index + 1) % period_len;
            continue;
        }
        return false;
    }
    return true;
}

auto solve(std::span<const uint8_t> input_bytes) -> int64_t {

    std::array<uint8_t, 6> all_colors = {'r', 'o', 'y', 'g', 'b', 'v'};
    std::vector<std::vector<std::vector<uint8_t>>> all_periods = {};

    std::vector<std::vector<uint8_t>> empty1{};
    all_periods.push_back(empty1);

    for (uint8_t color : all_colors) {

        std::vector<uint8_t> color_vec{color};
        all_periods.at(0).push_back(color_vec);
    }

    for (size_t i = 1; i < 9; i++) {
        std::vector<std::vector<uint8_t>> empty{};
        all_periods.push_back(empty);
        std::vector<std::vector<uint8_t>> new_all_colors{};
        for (uint8_t color : all_colors) {
            for (std::vector<uint8_t> period : all_periods.at(i - 1)) {
                std::vector<uint8_t> new_period = period;
                new_period.push_back(color);
                all_periods.at(i).push_back(new_period);
            }
        }
    }

    int64_t sum = 0;

    std::vector<uint8_t> barcode{};

    for (uint8_t byte : input_bytes) {
        if (byte != '\n') {
            barcode.push_back(byte);
        } else /* we have a full barcode*/ {

            // std::println("barcode is: {}", barcode);
            for (size_t min_period_index = 0; min_period_index < 9;
                 min_period_index++) {
                for (std::vector<uint8_t> period :
                     all_periods.at(min_period_index)) {
                    if (period_creates_barcode_up_to_len(period, barcode)) {
                        // std::println("period: {} creates barcode: {}",
                        // period,
                        //              barcode);
                        sum += min_period_index + 1;
                        goto found;
                    }
                }
            }

        found:;
            barcode.clear();
        }
    }

    return sum;
}

int main() { return harness::run<solve>(); }
