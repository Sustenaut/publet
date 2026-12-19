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

.PHONY: bootstrap matrix spec-coverage coverage-check script-tests conformance verify-suite verify-optional \
        guard-deps guard-floats guard-eval guard-rules guard-msrv check clean \
        release-check release-pr design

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

release-check: ## Check this branch records its changes, or is a correct release (BASE=origin/main)
	pubrel check $(or $(BASE),origin/main)

release-pr: ## Cut a release: publish the package publet and open a release PR
	pubrel prepare

# The crates released on their own: what each would publish, packaged and
# compiled exactly as crates.io would receive it.
PUBLISHED := publet-core publet-algorithms publet-graph
# pubrules.mk writes and checks SUPPLY-CHAIN.md for these.
SUPPLY_CHAIN_CRATES = $(PUBLISHED)

# The published crates' minimum Rust version, as their manifests declare it.
# CI passes the lowest rust-version any package states, which is this.
MSRV := $(shell sed -n 's/^rust-version = "\(.*\)"/\1/p' crates/publet-core/Cargo.toml)

guard-msrv: ## Fail if the published crates (and publet-lint, which publet-graph builds on) declare different minimum Rust versions
	@for crate in $(PUBLISHED) publet-lint; do \
	  test "$(MSRV)" = "$$(sed -n 's/^rust-version = "\(.*\)"/\1/p' crates/$$crate/Cargo.toml)" \
	    || { echo "$$crate does not declare publet-core's minimum Rust version, $(MSRV)"; exit 1; }; \
	done

check: sync-check fmt-check lint guard-floats guard-deps guard-eval guard-rules guard-msrv test doc functional spec-coverage script-tests vectors-check publish-check doc-coverage-check supply-chain-check vet deny ## Everything CI runs

clean: ## Remove build artifacts
	$(CARGO) clean
	rm -rf .pytest_cache tests/.pytest_cache

matrix: ## Cross-architecture determinism matrix (needs podman)
	./tools/matrix.sh $(ARGS)
