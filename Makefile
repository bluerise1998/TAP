.PHONY: bs cc server cli

BACON := $(shell command -v bacon 2>/dev/null || echo "$(HOME)/.cargo/bin/bacon")

bs:
	@$(BACON) run-server

server:
	@$(BACON) run-server

cc:
	@cargo run -p tap-cli --bin tap-cli
cli:
	@cargo run --bin tap-cli 127.0.0.1:4242
