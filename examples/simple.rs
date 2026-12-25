//! Simple CSP: Two variables with an implication
//!
//! Variables: a, b ∈ {Neg, Zero, Pos}
//! Constraint: a = Neg ⟹ b = Neg
//!
//! Usage:
//!   cargo run --example simple

use constraint_playground::{format_assignment, solve_csp, TernaryWeight, CSP};

fn main() {
    println!("=== Simple CSP: Implication ===");
    println!("Variables: a, b ∈ {{Neg, Zero, Pos}}");
    println!("Constraint: a = Neg ⟹ b = Neg\n");

    let mut csp = CSP::new();
    csp.add_variable(
        "a",
        vec![TernaryWeight::Neg, TernaryWeight::Zero, TernaryWeight::Pos],
    );
    csp.add_variable(
        "b",
        vec![TernaryWeight::Neg, TernaryWeight::Zero, TernaryWeight::Pos],
    );

    csp.add_imply("a", TernaryWeight::Neg, "b", TernaryWeight::Neg);

    match solve_csp(&csp) {
        Some(assignment) => println!("{}", format_assignment(&assignment)),
        None => println!("No solution found!"),
    }
}
