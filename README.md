# Constraint Playground

> Constraints → silicon in 5 minutes. Clone, edit, compile.

The "silicon" is a sketch: the layout is one square for each variable. It is not a circuit.

A hands-on playground for **Constraint Satisfaction Problems (CSP)** — define variables, set constraints, solve with backtracking search, and generate **GDSII layout** from the result.

Powered by the [guard2mask](https://github.com/SuperInstance/guard2mask) CSP solver.

## Quick Start

```bash
git clone https://github.com/SuperInstance/constraint-playground
cd constraint-playground
make solve    # Solves the constraint satisfaction problem
make gdsii    # Generates GDSII layout from solved assignment
make view     # (future) Opens the GDSII in a viewer
```

## Known problems

The pinned version of guard2mask has these faults:

- The `.gds` file is corrupt. Readers such as gdstk reject it.
- The solver can report no solution when one exists.
- Which variable gets which layer can change from run to run.

They are fixed in [guard2mask pull request 1](https://github.com/SuperInstance/guard2mask/pull/1). Once it is merged, run `cargo update -p guard2mask`.

## Examples

| File | Description |
|------|-------------|
| `examples/simple.rs` | Two variables with an implication — the simplest CSP |
| `examples/intermediate.rs` | Three variables with multiple constraints |
| `examples/throttle_controller.rs` | Boat throttle controller with 3 variables and realistic constraints |

## How It Works

1. **Define variables** with ternary domains (`Neg`, `Zero`, `Pos`)
2. **Add constraints** — `Imply` (if X = A then Y = B) or `ForbidBoth` (X = A and Y = B can't happen)
3. **Solve** — the solver uses AC-3 preprocessing, MRV heuristic, forward checking, and conflict-directed backjumping
4. **Generate GDSII** — each variable assignment becomes a 500nm via on layers 1-3, positioned by value

## Build

```bash
cargo build
cargo test    # one doc test
```

## License

MIT OR Apache-2.0
