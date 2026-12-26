SHELL := /bin/bash
PY := .venv/bin/python
export PATH := $(CURDIR)/target/tools:$(PATH)
.PHONY: install install-app install-site verify-app dev fmt lint check test build docs preview verify package clean

install: install-app install-site
install-app:
	cargo fetch --locked
	bash scripts/actionlint.sh
install-site:
	rustup target add wasm32-unknown-unknown
	python3 -m venv .venv
	$(PY) -m pip install --disable-pip-version-check --require-hashes -r scripts/requirements.txt

dev:
	cargo run --locked
fmt:
	cargo fmt --all
lint:
	cargo fmt --all -- --check
	cargo clippy --locked --all-targets -- -D warnings
	actionlint .github/workflows/*.yml
	python3 scripts/size.py
check:
	cargo check --locked --all-targets
test:
	cargo test --locked
	python3 -m unittest discover -s scripts
build:
	cargo build --locked --release
docs:
	cargo build --locked --release --example site
	cargo rustc --locked --release --example validator --target wasm32-unknown-unknown -- -Cstrip=symbols
	$(PY) scripts/site.py
	node scripts/test-validator.mjs
preview: docs
	$(PY) -m http.server --bind 127.0.0.1 --directory target/site 8000
package: build
	python3 scripts/package.py
verify-app: lint check test package
verify: verify-app docs
	node scripts/test-validator.mjs target/release/retto
clean:
	cargo clean
	rm -rf .venv
