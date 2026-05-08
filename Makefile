# Constraint Playground — Makefile
# Solve CSPs and generate GDSII layout

SOLVER_EXAMPLE ?= throttle_controller

.PHONY: all solve gdsii view test clean

all: test

## Solve: runs the selected CSP example (default: throttle_controller)
solve:
	cargo run --example $(SOLVER_EXAMPLE)

## GDSII: solve and generate GDSII layout
gdsii:
	mkdir -p output
	cargo run --example $(SOLVER_EXAMPLE) -- --gdsii output/$(SOLVER_EXAMPLE).gds
	@echo "GDSII written to output/$(SOLVER_EXAMPLE).gds"

## Test: run all tests
test:
	cargo test

## List available examples
list:
	@echo "Available examples:"
	@ls examples/*.rs | sed 's/examples\///;s/\.rs//' | while read e; do echo "  make solve SOLVER_EXAMPLE=$$e"; done

## Clean build artifacts
clean:
	cargo clean
	rm -rf output/

## (future) Open GDSII in viewer
view:
	@echo "GDSII viewer not yet available."
	@echo "Try: make gdsii SOLVER_EXAMPLE=intermediate"
	@echo "Then open output/intermediate.gds in your GDSII viewer (KLayout, etc.)"
