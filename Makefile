.DEFAULT_GOAL := help
ID ?= cancer
GROUP ?= all
JOBS ?= 3
MAX_MIB ?= 128
PYTHON ?= .venv/bin/python
ATLAS = cargo run --quiet --locked --release --bin atlas --

.PHONY: help build install list inspect plan download verify example setup-reference reference compare test test-reference fmt lint check site check-site preview

help:
	@printf '%s\n' \
	  'Bench Atlas  •  make TARGET [ID=bike] [GROUP=p1] [JOBS=3] [MAX_MIB=128]' \
	  '' \
	  '🧭  Discover' \
	  '  list             Catalogue (GROUP=all, native, p1–p5 or ID)' \
	  '  inspect          Complete JSON record for ID' \
	  '  plan             Sizes, destinations and provider terms for ID or phase' \
	  '' \
	  '📦  Acquire' \
	  '  download         Download pinned files for ID or phase; default cancer' \
	  '  verify           Verify the local cache offline' \
	  '  example          Use the Rust SDK to fetch a dataset' \
	  '' \
	  '🔬  Reference experiments (optional Python 3.12)' \
	  '  setup-reference  Install pinned dependencies into .venv' \
	  '  reference        Export splits and run the reference (ID=public for nine)' \
	  '  compare          Compare local scores with the frozen snapshot (GROUP=p1)' \
	  '' \
	  '🛠  Develop' \
	  '  build / install  Release binary / install atlas into Cargo bin' \
	  '  test / lint      Offline dataset tests / format and Clippy checks' \
	  '  check            Run Rust tests, lint and check generated files' \
	  '  test-reference   Run optional offline reference tests' \
	  '  fmt              Format Rust sources' \
	  '' \
	  '📚  Publish' \
	  '  site             Regenerate reports, manifest, guides, Pages and sitemap' \
	  '  check-site       Check for stale generated files without modifying them' \
	  '  preview          Serve docs on http://127.0.0.1:8000'

build:
	cargo build --locked --release
install:
	cargo install --locked --path . --bin atlas

list:
	@$(ATLAS) list "$(GROUP)"
inspect:
	@$(ATLAS) inspect "$(ID)"
plan:
	@$(ATLAS) download "$(ID)" --dry-run --jobs 1 --max-mib "$(MAX_MIB)"
download:
	@$(ATLAS) download "$(ID)" --jobs "$(JOBS)" --max-mib "$(MAX_MIB)"
verify:
	@$(ATLAS) verify "$(ID)" --jobs "$(JOBS)"
example:
	cargo run --locked --release --example download -- "$(ID)"

setup-reference:
	python3.12 -m venv .venv
	$(PYTHON) -m pip install -r requirements.txt
reference:
	$(PYTHON) atlas.py "$(ID)" --export
compare:
	@$(ATLAS) compare "$(GROUP)"

test:
	cargo test --locked
test-reference:
	$(PYTHON) -m unittest -v
fmt:
	cargo fmt --all
lint:
	cargo fmt --all --check
	cargo clippy --locked --all-targets -- -D warnings
check: lint test check-site

site:
	cargo run --quiet --locked --example site
check-site:
	cargo run --quiet --locked --example site -- --check
preview:
	python3 -m http.server 8000 -d docs --bind 127.0.0.1
