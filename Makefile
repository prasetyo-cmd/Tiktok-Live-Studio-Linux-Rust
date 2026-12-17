.PHONY: build run test clean
build:
	cargo build --release
run:
	cargo run --release
test:
	cargo test
clean:
	cargo clean
