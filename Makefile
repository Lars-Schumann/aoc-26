CXXFLAGS := $(shell cat compile_flags.txt) -O2 -g
SANFLAGS := $(shell cat compile_flags.txt) -O1 -g \
			-fno-omit-frame-pointer \
            -fsanitize=address,undefined \
			-fno-sanitize-recover=all \
            -D_GLIBCXX_ASSERTIONS

.PRECIOUS: build/% build/san/%

build/san/%: %.cpp compile_flags.txt
	@mkdir -p $(@D)
	$(CXX) $(SANFLAGS) $< -o $@

build/%: %.cpp compile_flags.txt
	@mkdir -p $(@D)
	$(CXX) $(CXXFLAGS) $< -o $@

# make run/day00/part1   (stdin: day00/input.txt)
run/%: build/%
	./$< < $(dir $*)input.txt

# make san/day00/part2   (sanitized, stdin: day00/input.txt)
san/%: build/san/%
	./$< < $(dir $*)input.txt

# make bench/day00/part1 (hyperfine, stdin: day00/input.txt)
bench/%: build/%
	hyperfine -N --warmup 100 --metrics time_wall_clock:us,memory_peak_resident:KiB --input $(dir $*)input.txt ./$<
