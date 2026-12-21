.DEFAULT_GOAL := help
ifneq ($(filter benchmark reproduce,$(MAKECMDGOALS)),)
ID ?= movies
else ifneq ($(filter plan-sample sample verify-sample,$(MAKECMDGOALS)),)
ID ?= higgs
else ifneq ($(filter inventory check-inventory,$(MAKECMDGOALS)),)
ID ?= digits
else
ID ?= cancer
endif
GROUP ?= $(if $(filter check-access,$(MAKECMDGOALS)),kaggle,all)
DATA_DIR ?= data
REFERENCE_DIR ?=
JOBS ?= 1
MAX_MIB ?= 128
PYTHON ?= .venv/bin/python
PAPER_PYTHON ?= uv run --no-project --python 3.12 --with-requirements paper/requirements.txt python
ATLAS = cargo run --quiet --locked --release --bin atlas --

.PHONY: help build install list inspect access check-access plan download download-all verify plan-sample sample verify-sample example inventory check-inventory prepare profile read-split ames-train parity benchmark reproduce audit setup-reference reference compare test test-reference fmt lint check site site-art check-site preview
.PHONY: paper paper-site paper-check paper-package

help:
	@printf '%s\n' \
	  'Bench Atlas  •  make TARGET [ID=bike] [GROUP=p1] [JOBS=1] [MAX_MIB=128]' \
	  '' \
	  '🧭  Discover' \
	  '  list             Catalogue (GROUP=all, native, kaggle, p1–p5 or ID)' \
	  '  inspect          Complete JSON record for ID' \
	  '  plan             Sizes, destinations and provider terms for ID or phase' \
	  '' \
	  '📦  Acquire' \
	  '  access           Ranked local access and size checks (GROUP=all)' \
	  '  check-access     Probe remote access without saving data (GROUP=kaggle)' \
	  '  download         Fetch or import ID, phase or kaggle; default cancer' \
	  '  download-all     Try every workload in rank order; report all blockers' \
	  '  verify           Verify the local cache offline' \
	  '  plan-sample      Review a small development slice (ID=higgs or all)' \
	  '  sample           Download the named slice only, under DATA_DIR/samples' \
	  '  verify-sample    Check sample hashes offline, separate from full data' \
	  '  inventory        Audit raw records (ID=digits, news, imdb, cifar or all)' \
	  '  check-inventory  Compare local counts and overlaps with the published audit' \
	  '  example          Use the Rust SDK to fetch a dataset' \
	  '' \
	  '📊  Prepare offline (after download)' \
	  '  prepare          Write train/test CSVs, row IDs, schema and profile' \
	  '  profile          Calculate the aggregate profile only' \
	  '  read-split       Read the Bike training set with the Rust SDK' \
	  '  ames-train       Export only the checked House Prices training CSV' \
	  '' \
	  '🦀  Rust experiments (offline)' \
	  '  benchmark        Fit baselines (ID=movies, har, news, imdb, digits or all)' \
	  '  reproduce        Check published partitions, diagnostics and scores' \
	  '  audit            Rebuild evidence from cache (GROUP=all, p1–p5 or ID)' \
	  '                   Optional DATA_DIR=data, REFERENCE_DIR=out for Mac parity' \
	  '' \
	  '🔬  Reference experiments (optional Python 3.12)' \
	  '  setup-reference  Install pinned dependencies into .venv' \
	  '  reference        Export splits and run the reference (ID=public for nine)' \
	  '  parity           Compare Rust rows with local Python exports' \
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
	  '  paper            Build the PDF and HTML from frozen evidence (see paper/)' \
	  '  paper-site       Refresh the HTML edition in docs/paper/' \
	  '  paper-check      Check the manuscript, release files and published HTML' \
	  '  paper-package    Assemble the manuscript release under paper/build/release/' \
	  '  site             Regenerate reports, guides, Pages, field map and sitemap' \
	  '  site-art         Resize the banner, map and card artwork (needs cwebp)' \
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
access:
	@$(ATLAS) access "$(GROUP)" --data-dir "$(DATA_DIR)" --max-mib "$(MAX_MIB)"
check-access:
	@$(ATLAS) access "$(GROUP)" --probe --data-dir "$(DATA_DIR)" --max-mib "$(MAX_MIB)"
plan:
	@$(ATLAS) download "$(ID)" --dry-run --jobs 1 --max-mib "$(MAX_MIB)" --data-dir "$(DATA_DIR)"
download:
	@$(ATLAS) download "$(ID)" --jobs "$(JOBS)" --max-mib "$(MAX_MIB)" --data-dir "$(DATA_DIR)"
download-all:
	@$(ATLAS) download all --jobs 1 --max-mib "$(MAX_MIB)" --data-dir "$(DATA_DIR)"
verify:
	@$(ATLAS) verify "$(ID)" --jobs "$(JOBS)" --data-dir "$(DATA_DIR)"
plan-sample:
	@$(ATLAS) sample "$(ID)" --dry-run --max-mib "$(MAX_MIB)" --data-dir "$(DATA_DIR)"
sample:
	@$(ATLAS) sample "$(ID)" --max-mib "$(MAX_MIB)" --data-dir "$(DATA_DIR)"
verify-sample:
	@$(ATLAS) sample "$(ID)" --offline --data-dir "$(DATA_DIR)"
inventory:
	@$(ATLAS) inventory "$(ID)" --data-dir "$(DATA_DIR)"
check-inventory:
	@$(ATLAS) inventory "$(ID)" --check-snapshot --data-dir "$(DATA_DIR)"
example:
	cargo run --locked --release --example download -- "$(ID)" "$(DATA_DIR)"

prepare:
	@$(ATLAS) prepare "$(ID)" --data-dir "$(DATA_DIR)"
profile:
	@$(ATLAS) profile "$(ID)" --data-dir "$(DATA_DIR)"
read-split:
	@cargo run --locked --quiet --release --example read_split -- "$(DATA_DIR)"
ames-train:
	@$(ATLAS) ames-train --data-dir "$(DATA_DIR)"

benchmark:
	@$(ATLAS) benchmark "$(ID)" --data-dir "$(DATA_DIR)"
reproduce:
	@$(ATLAS) benchmark "$(ID)" --check-snapshot --data-dir "$(DATA_DIR)"
audit: export CARGO_NET_OFFLINE := true
audit: check-site
	@cargo run --locked --quiet --release --example audit -- "$(GROUP)" --data-dir "$(DATA_DIR)" $(if $(REFERENCE_DIR),--reference-dir "$(REFERENCE_DIR)")

setup-reference:
	python3.12 -m venv .venv
	$(PYTHON) -m pip install -r requirements.txt
reference:
	$(PYTHON) atlas.py "$(ID)" --export
parity:
	@$(ATLAS) profile "$(ID)" --check-reference --data-dir "$(DATA_DIR)"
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

paper paper-site paper-check paper-package:
	@$(PAPER_PYTHON) paper/build.py $@

site:
	cargo run --quiet --locked --example site
THUMBNAILS = $(patsubst %/symbol.webp,%/thumb.webp,$(wildcard docs/datasets/*/symbol.webp))
site-art: docs/hero.webp docs/hero-600.webp docs/hero-1080.webp \
          docs/islands.webp docs/islands-480.webp docs/islands-804.webp docs/islands-1080.webp $(THUMBNAILS)
docs/hero.webp: docs/hero.png
	@cwebp -quiet -resize 1800 0 -m 6 -q 87 $< -o $@
docs/hero-%.webp: docs/hero.png
	@cwebp -quiet -resize $* 0 -m 6 -q 87 $< -o $@
docs/islands.webp: assets/bench-atlas/archipelago.png
	@cwebp -quiet -q 88 -m 6 -mt $< -o $@
docs/islands-%.webp: assets/bench-atlas/archipelago.png
	@cwebp -quiet -resize $* 0 -m 6 -q 84 $< -o $@
docs/datasets/%/thumb.webp: docs/datasets/%/symbol.webp
	@cwebp -quiet -resize 160 160 -m 6 -q 83 -alpha_q 90 $< -o $@
check-site:
	cargo run --quiet --locked --example site -- --check
preview:
	python3 -m http.server 8000 -d docs --bind 127.0.0.1
