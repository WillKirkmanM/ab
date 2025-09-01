use crate::{experiment::Experiment, variant::Variant};

pub mod experiment;
pub mod variant;

fn main() {
    // 1. Define the variants for our button color test.
    let button_color_experiment = Experiment::new(
        "button-color-test",
        vec![
            Variant::new("control-blue", 0.5),   // 50% of users
            Variant::new("treatment-green", 0.5), // 50% of users
        ],
    );

    // 2. Simulate assigning different users to the experiment.
    let user_a = "user-id-12345";
    let user_b = "user-id-67890";
    let user_c = "user-id-abcde";

    if let Some(variant) = button_color_experiment.assign_user(user_a) {
        println!("User A ('{}') is in variant: {}", user_a, variant.name);
        match variant.name.as_str() {
            "control-blue" => println!("-> Showing the BLUE button."),
            "treatment-green" => println!("-> Showing the GREEN button."),
            _ => {}
        }
    }
    
    if let Some(variant) = button_color_experiment.assign_user(user_b) {
        println!("User B ('{}') is in variant: {}", user_b, variant.name);
        match variant.name.as_str() {
            "control-blue" => println!("-> Showing the BLUE button."),
            "treatment-green" => println!("-> Showing the GREEN button."),
            _ => {}
        }
    }

    // Notice that the same user will ALWAYS get the same variant.
    if let Some(variant) = button_color_experiment.assign_user(user_a) {
        println!("\nChecking User A ('{}') again. Assigned to variant: {}", user_a, variant.name);
    }
}