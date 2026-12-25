//! Boat Throttle Controller CSP
//!
//! A realistic constraint satisfaction problem for a boat's throttle controller:
//! - throttle_position: Neg (idle), Zero (half), Pos (full)
//! - engine_rpm: Neg (low), Zero (cruise), Pos (high)
//! - rudder_angle: Neg (port), Zero (center), Pos (starboard)
//!
//! Constraints:
//!   - Imply(throttle=Idle, engine_rpm=Low)
//!   - ForbidBoth(throttle=Full, engine_rpm=Low)
//!
//! Usage:
//!   cargo run --example throttle_controller [-- --gdsii output.gds]

use constraint_playground::{
    format_assignment, format_gdsii_summary, generate_gdsii, generate_patterns, solve_csp,
    write_gdsii_file, TernaryWeight, CSP,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let gdsii_output = if args.len() > 2 && args[1] == "--gdsii" {
        Some(args[2].clone())
    } else {
        None
    };

    println!("=== Boat Throttle Controller CSP ===");
    println!();

    let mut csp = CSP::new();

    csp.add_variable(
        "throttle_position",
        vec![TernaryWeight::Neg, TernaryWeight::Zero, TernaryWeight::Pos],
    );
    csp.add_variable(
        "engine_rpm",
        vec![TernaryWeight::Neg, TernaryWeight::Zero, TernaryWeight::Pos],
    );
    csp.add_variable(
        "rudder_angle",
        vec![TernaryWeight::Neg, TernaryWeight::Zero, TernaryWeight::Pos],
    );

    // Idle throttle → low RPM
    csp.add_imply(
        "throttle_position",
        TernaryWeight::Neg,
        "engine_rpm",
        TernaryWeight::Neg,
    );

    // Full throttle can't have low RPM
    csp.add_forbid_both(
        "throttle_position",
        TernaryWeight::Pos,
        "engine_rpm",
        TernaryWeight::Neg,
    );

    println!("Variables:");
    println!("  throttle_position ∈ {{Neg (idle), Zero (half), Pos (full)}}");
    println!("  engine_rpm        ∈ {{Neg (low), Zero (cruise), Pos (high)}}");
    println!("  rudder_angle      ∈ {{Neg (port), Zero (center), Pos (starboard)}}");
    println!();
    println!("Constraints:");
    println!("  Imply(throttle=Idle, engine_rpm=Low)");
    println!("  ForbidBoth(throttle=Full, engine_rpm=Low)");
    println!();

    match solve_csp(&csp) {
        Some(assignment) => {
            println!("\n{}", format_assignment(&assignment));
            println!("=== Interpretation ===");
            let mut sorted: Vec<_> = assignment.values.iter().collect();
            sorted.sort_by_key(|(var, _)| *var);
            for (var, val) in sorted {
                let desc = match (var.as_str(), val) {
                    ("throttle_position", TernaryWeight::Neg) => "throttle is idle",
                    ("throttle_position", TernaryWeight::Zero) => "throttle at half (cruise)",
                    ("throttle_position", TernaryWeight::Pos) => "throttle at full",
                    ("engine_rpm", TernaryWeight::Neg) => "engine at low RPM",
                    ("engine_rpm", TernaryWeight::Zero) => "engine at cruise RPM",
                    ("engine_rpm", TernaryWeight::Pos) => "engine at high RPM",
                    ("rudder_angle", TernaryWeight::Neg) => "rudder turned port",
                    ("rudder_angle", TernaryWeight::Zero) => "rudder centered",
                    ("rudder_angle", TernaryWeight::Pos) => "rudder turned starboard",
                    _ => "unknown",
                };
                println!("  {}: {}", var, desc);
            }

            let patterns = generate_patterns(&assignment);
            println!("\n{}", format_gdsii_summary(&patterns));

            if let Some(path) = gdsii_output {
                let gdsii = generate_gdsii(&patterns);
                match write_gdsii_file(&path, &gdsii) {
                    Ok(_) => println!("GDSII written to {}", path),
                    Err(e) => eprintln!("Error: {}", e),
                }
            }
        }
        None => println!("No solution found!"),
    }
}
