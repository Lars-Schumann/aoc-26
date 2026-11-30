CXXFLAGS := $(shell cat compile_flags.txt) -O2 -g
SANFLAGS := $(shell cat compile_flags.txt) -O1 -g \
			-fno-omit-frame-pointer \
            -fsanitize=address,undefined \
			-fno-sanitize-recover=all \
            -D_GLIBCXX_ASSERTIONS

.PRECIOUS: build/% build/san/%

build/%: %.cpp compile_flags.txt
	@mkdir -p $(@D)
	$(CXX) $(CXXFLAGS) $< -o $@

build/san/%: %.cpp compile_flags.txt
	@mkdir -p $(@D)
	$(CXX) $(SANFLAGS) $< -o $@

run-%: build/%
	./$<

san-%: build/san/%
	./$<
