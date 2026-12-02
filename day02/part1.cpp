#include "../common/harness.hpp"

#include <cstdint>
#include <span>

// roygbv

auto byte_to_num(uint8_t byte) -> int64_t {
  if (byte == 'r') {
    return 0;
  } else if (byte == 'o') {
    return 1;
  } else if (byte == 'y') {
    return 2;
  } else if (byte == 'g') {
    return 3;
  } else if (byte == 'b') {
    return 4;
  } else if (byte == 'v') {
    return 5;
  }

  throw;
}

auto distance_chars(uint8_t from, uint8_t to) -> uint64_t {
  int64_t from_num = byte_to_num(from);
  int64_t to_num = byte_to_num(to);

  int64_t res = to_num - from_num;

  if (res <= 0) {
    res += 6;
  }

  return static_cast<uint64_t>(res);
}

auto solve(std::span<const uint8_t> input_bytes) -> uint64_t {

  uint64_t sum = 0;

  uint8_t current = 'r';

  for (uint8_t next : input_bytes) {
    sum += distance_chars(current, next);
    current = next;
  }

  return sum;
}

int main() { return harness::run<solve>(); }
