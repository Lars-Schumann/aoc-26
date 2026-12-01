#include "../common/harness.hpp"

#include <cstddef>
#include <cstdint>
#include <span>
#include <spanstream>
#include <string>
#include <string_view>

auto solve(std::span<const std::uint8_t> input_bytes) {
  const std::string_view input_string{
      reinterpret_cast<const char *>(input_bytes.data()), input_bytes.size()};
  std::ispanstream input_stream{input_string};

  std::string line;
  std::size_t lines = 0;
  while (std::getline(input_stream, line)) {
    ++lines;
  }
  return lines;
}

int main() { return harness::run<solve>(); }
