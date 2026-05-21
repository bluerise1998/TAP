.PHONY: bs cc server cli gui run-server run-client run-client-gui lint clean test install-deps

BACON := $(shell command -v bacon 2>/dev/null || echo "$(HOME)/.cargo/bin/bacon")

bs:
	@$(BACON) run-server

server:
	@$(BACON) run-server

cc:
	@cargo run -p tap-cli --bin tap-cli
cli:
	@cargo run --bin tap-cli 127.0.0.1:4242

gui:
	@cargo run -p tap-gui --bin tap-gui

run-server: server

run-client: cli

run-client-gui: gui

install-deps:
	@cargo fetch

lint:
	@cargo clippy --workspace --all-targets --all-features

test:
	@cargo test --workspace

clean:
	@cargo clean
