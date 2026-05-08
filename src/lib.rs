//! Constraint Playground — Re-exports from guard2mask CSP solver
//!
//! Everything you need to define and solve constraint satisfaction problems.
//!
//! # Usage
//! ```rust
//! use constraint_playground::{CSP, TernaryWeight, solve_csp, format_assignment};
//!
//! let mut csp = CSP::new();
//! csp.add_variable("x", vec![TernaryWeight::Neg, TernaryWeight::Pos]);
//! csp.add_variable("y", vec![TernaryWeight::Neg, TernaryWeight::Pos]);
//! csp.add_imply("x", TernaryWeight::Neg, "y", TernaryWeight::Neg);
//!
//! if let Some(assignment) = solve_csp(&csp) {
//!     println!("{}", format_assignment(&assignment));
//! }
//! ```

pub use guard2mask::{
    CSP, CSPConstraint, TernaryWeight,
    Assignment, GDSIIOutput, ViaPattern,
    solve_csp, format_assignment,
    generate_patterns, generate_gdsii, write_gdsii_file,
    generate_gdsii_file, format_gdsii_summary,
};
