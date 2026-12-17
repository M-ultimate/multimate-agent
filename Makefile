.PHONY: check release
check:
	cargo fmt -- --check
	cargo clippy --all-targets -- -D warnings
	cargo test
release:
	cargo build --release
