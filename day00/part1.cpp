#include <iostream>
#include <print>
#include <string>

int main() {
  std::string line;
  int lines = 0;
  while (std::getline(std::cin, line)) {
    ++lines;
  }

  std::println("day 00, part 1: {} lines", lines);
}
