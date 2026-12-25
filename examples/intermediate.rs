//! Intermediate CSP: Three variables with multiple constraints
//!
//! Variables: x, y, z ∈ {Neg, Zero, Pos}
//! Constraints:
//!   - x = Neg ⟹ y = Pos
//!   - ForbidBoth(x = Pos, z = Neg)
//!   - y = Zero ⟹ z = Zero
//!
//! Expected solution example: x = Neg, y = Pos, z = Neg
//! (or any where x=Neg, y=Pos, and z ≠ Neg when x=Pos)
//!
//! Usage:
//!   cargo run --example intermediate

use constraint_playground::{format_assignment, solve_csp, TernaryWeight, CSP};

fn main() {
    println!("=== Intermediate CSP ===");
    println!("Variables: x, y, z ∈ {{Neg, Zero, Pos}}");
    println!("Constraints:");
    println!("  x = Neg ⟹ y = Pos");
    println!("  ForbidBoth(x = Pos, z = Neg)");
    println!("  y = Zero ⟹ z = Zero\n");

    let mut csp = CSP::new();
    csp.add_variable(
        "x",
        vec![TernaryWeight::Neg, TernaryWeight::Zero, TernaryWeight::Pos],
    );
    csp.add_variable(
        "y",
        vec![TernaryWeight::Neg, TernaryWeight::Zero, TernaryWeight::Pos],
    );
    csp.add_variable(
        "z",
        vec![TernaryWeight::Neg, TernaryWeight::Zero, TernaryWeight::Pos],
    );

    csp.add_imply("x", TernaryWeight::Neg, "y", TernaryWeight::Pos);
    csp.add_forbid_both("x", TernaryWeight::Pos, "z", TernaryWeight::Neg);
    csp.add_imply("y", TernaryWeight::Zero, "z", TernaryWeight::Zero);

    match solve_csp(&csp) {
        Some(assignment) => println!("{}", format_assignment(&assignment)),
        None => println!("No solution found!"),
    }
}
