CXXFLAGS := $(shell cat compile_flags.txt) -O2 -g
SANFLAGS := $(shell cat compile_flags.txt) -O1 -g \
			-fno-omit-frame-pointer \
            -fsanitize=address,undefined \
			-fno-sanitize-recover=all \
            -D_GLIBCXX_ASSERTIONS

.PRECIOUS: build/% build/san/% build/bench/%

build/san/%: %.cpp compile_flags.txt common/harness.hpp
	@mkdir -p $(@D)
	$(CXX) $(SANFLAGS) $< -o $@

build/bench/%: %.cpp compile_flags.txt common/harness.hpp
	@mkdir -p $(@D)
	$(CXX) $(CXXFLAGS) -DBENCH $< -o $@

build/%: %.cpp compile_flags.txt common/harness.hpp
	@mkdir -p $(@D)
	$(CXX) $(CXXFLAGS) $< -o $@

# make run/day00/part1   (stdin: day00/input.txt)
run/%: build/%
	./$< < $(dir $*)input.txt

# make san/day00/part1   (sanitized, stdin: day00/input.txt)
san/%: build/san/%
	./$< < $(dir $*)input.txt

# make bench/day00/part1 (nanobench, in-process: we only time solve())
bench/%: build/bench/%
	./$< < $(dir $*)input.txt