SHELL := /bin/bash
PY := .venv/bin/python
export PATH := $(CURDIR)/target/tools:$(PATH)
.PHONY: install dev fmt lint check test build docs preview verify package clean

install:
	rustup show active-toolchain
	rustup target add wasm32-unknown-unknown
	cargo fetch --locked
	python3 -m venv .venv
	$(PY) -m pip install --disable-pip-version-check --require-hashes -r scripts/requirements.txt
	bash scripts/actionlint.sh

dev:
	cargo run --locked
fmt:
	cargo fmt --all
lint:
	cargo fmt --all -- --check
	cargo clippy --locked --all-targets -- -D warnings
	actionlint .github/workflows/*.yml
	$(PY) scripts/size.py
check:
	cargo check --locked --all-targets
test:
	cargo test --locked
	$(PY) -m unittest discover -s scripts
build:
	cargo build --locked --release
docs: build
	cargo rustc --locked --release --example validator --target wasm32-unknown-unknown -- -Cstrip=symbols
	$(PY) scripts/site.py
	node scripts/test-validator.mjs
preview: docs
	$(PY) -m http.server --bind 127.0.0.1 --directory target/site 8000
package: build
	$(PY) scripts/package.py
verify: lint check test docs package
clean:
	cargo clean
	rm -rf .venv
