CARGO = cargo
TARGET_DIR = target

.PHONY: all test clean

all: $(TARGET_DIR)/release/rt

$(TARGET_DIR)/release/rt: src/*.rs
	$(CARGO) build --release

test: $(TARGET_DIR)/debug/deps/unit_tests
	$(CARGO) test

$(TARGET_DIR)/debug/deps/unit_tests: tests/*.rs src/*.rs
	$(CARGO) test --no-run

clean:
	$(CARGO) clean