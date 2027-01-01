# Single entry point. Every target resolves its own tools, so nothing here
# depends on the caller's PATH, shell profile, or which machine this is.
#
# The shared targets come from pubrules.mk, which pubrules manages: the ones the
# Rust crate standard requires (`make required` lists what CI runs), and
# help, venv, lock, sync-check, fmt, test, build and supply-chain. This file
# sets their scope and adds publet's own.
include pubrules.mk

.DEFAULT_GOAL := help
export PUBLET_BIN_DIR := $(CURDIR)/target/debug
CARGO_SCOPE := --workspace --all-features

# The Lean the proofs are built with, from its release on GitHub, by hash.
LEAN_VERSION := 4.36.0
LEAN_SHA256 := 2b7ab1ed8b92d2e6abfaf41344823b510064dbc9c0260cac73eb496ab2dea6eb
LEAN_HOME ?= $(CURDIR)/proofs/.lean/lean-$(LEAN_VERSION)-linux

.PHONY: bootstrap matrix spec-coverage coverage-check script-tests conformance verify-suite verify-optional \
        guard-deps guard-floats guard-eval guard-rules guard-msrv check clean \
        release-check release-pr design proofs

bootstrap: ## Prepare a bare machine (idempotent)
	./bootstrap.sh

spec-coverage: ## Report which normative statements have scenarios
	./tools/must-coverage.py --report=conformance/COVERAGE.md

coverage-check: spec-coverage ## Fail if the committed coverage report is stale
	git diff --exit-code conformance/COVERAGE.md

# The tests of the maintainer scripts in tools/, under coverage.
# The Cobertura report is what SonarQube Cloud reads for their Python.
script-tests: ## Test the maintainer scripts; Cobertura XML in coverage/scripts.xml
	mkdir -p coverage
	coverage run --rcfile=tools/tests/coveragerc -m pytest -q tools/tests
	coverage xml --rcfile=tools/tests/coveragerc -o coverage/scripts.xml

conformance: build ## Run only the scenarios exercising a normative statement
	pytest tests/ -q -m conformance

verify-suite: ## Prove the conformance suite detects a broken build
	./conformance/verify-suite.sh

verify-optional: ## Prove the optional layers are optional
	./conformance/verify-optional.sh

guard-deps: ## Enforce the dependency direction (plan section 3)
	./tools/check-deps.py

guard-floats: ## Enforce the no-floating-point rule (R8, plan 4.1)
	./tools/check-floats.sh

guard-eval: ## Enforce that evaluation output has not changed (R8)
	./tools/check-eval-digest.sh

guard-rules: ## Enforce that every operating rule is traceable to its code
	./tools/check-rules.py

# The design documents (design/), a pubdoc project: checked and every plan
# built, as CI's functional job runs it. Under CI, tools/doc-ci-setup.sh first
# installs the pinned uv and typst into ~/.local/bin; a laptop uses its own.
design: ## Check, verify the signed versions of, and build the design documents in design/
	$(if $(CI),./tools/doc-ci-setup.sh)
	PATH="$$HOME/.local/bin:$$PATH" ./pubdoc check design
	PATH="$$HOME/.local/bin:$$PATH" ./pubdoc verify design
	PATH="$$HOME/.local/bin:$$PATH" ./pubdoc build design

proofs: $(VENV) $(LEAN_HOME)/bin/lake ## Check the Lean proofs, and that publet-core answers as they say (x86-64 Linux)
	cd proofs && PATH="$(LEAN_HOME)/bin:$$PATH" lake build
	cd proofs/answers && $(CARGO) build --release --locked
	cd proofs && PATH="$(LEAN_HOME)/bin:$$PATH" pytest -q $(PYTEST_ARGS)

$(LEAN_HOME)/bin/lake:
	mkdir -p proofs/.lean
	curl -fsSL --retry 3 -o proofs/.lean/lean.tar.zst https://github.com/leanprover/lean4/releases/download/v$(LEAN_VERSION)/lean-$(LEAN_VERSION)-linux.tar.zst
	echo "$(LEAN_SHA256)  proofs/.lean/lean.tar.zst" | sha256sum -c -
	tar --zstd -xf proofs/.lean/lean.tar.zst -C proofs/.lean
	rm proofs/.lean/lean.tar.zst

release-check: ## Check this branch records its changes, or is a correct release (BASE=origin/main)
	pubrel check $(or $(BASE),origin/main)

# What pubrel can work out of this branch's changes: the notes that follow from
# the code alone, and a question for each part that doesn't. It refuses nothing.
change-notes: $(VENV) ## Say which changes to record can be calculated, and ask about the rest (BASE=origin/main)
	@PATH="$$PWD/.venv/bin:$$PATH" pubrel propose $(or $(BASE),origin/main)

release-pr: ## Cut a release: publish the package publet and open a release PR
	pubrel prepare

# The crates released on their own: what each would publish, packaged and
# compiled exactly as crates.io would receive it.
PUBLISHED := publet-core publet-algorithms publet-graph publet-lint publet-domain publet-store publet-net
# pubrules.mk writes and checks SUPPLY-CHAIN.md for these.
SUPPLY_CHAIN_CRATES = $(PUBLISHED)

# The published crates' minimum Rust version, as their manifests declare it.
# CI passes the lowest rust-version any package states, which is this.
# publet-store and publet-net are not among them: they ask for the
# workspace's toolchain.
MSRV_CRATES := $(filter-out publet-store publet-net,$(PUBLISHED))
msrv: PUBLISHED_CRATES = $(MSRV_CRATES)
MSRV := $(shell sed -n 's/^rust-version = "\(.*\)"/\1/p' crates/publet-core/Cargo.toml)

guard-msrv: ## Fail if the crates tested on the minimum Rust version declare another
	@for crate in $(MSRV_CRATES); do \
	  test "$(MSRV)" = "$$(sed -n 's/^rust-version = "\(.*\)"/\1/p' crates/$$crate/Cargo.toml)" \
	    || { echo "$$crate does not declare publet-core's minimum Rust version, $(MSRV)"; exit 1; }; \
	done

check: sync-check fmt-check lint guard-floats guard-deps guard-eval guard-rules guard-msrv test doc rules spec-coverage script-tests vectors-check publish-check doc-coverage-check supply-chain-check vet deny ## Everything CI runs

clean: ## Remove build artifacts
	$(CARGO) clean
	rm -rf .pytest_cache tests/.pytest_cache

matrix: ## Cross-architecture determinism matrix (needs podman)
	./tools/matrix.sh $(ARGS)
