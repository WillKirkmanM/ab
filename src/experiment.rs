use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::variant::Variant;

/// Represents an A/B test experiment.
///
/// # Fields
/// * `name` - The name of the experiment (e.g., "new-checkout-flow").
/// * `variants` - A vector of `Variant` structs that are part of this experiment.
#[derive(Debug, Clone)]
pub struct Experiment {
    pub name: String,
    pub variants: Vec<Variant>,
}

impl Experiment {
    /// Creates a new experiment.
    ///
    /// It's important to ensure that the sum of weights for all variants equals 1.0.
    pub fn new(name: &str, variants: Vec<Variant>) -> Self {
        let total_weight: f64 = variants.iter().map(|v| v.weight).sum();
        if (total_weight - 1.0).abs() > f64::EPSILON {
            // Using a small epsilon for floating-point comparison
            eprintln!("Warning: The sum of variant weights for experiment '{}' is not 1.0. It is {}.", name, total_weight);
        }

        Experiment {
            name: name.to_string(),
            variants,
        }
    }

    /// Assigns a user to a variant based on their ID.
    ///
    /// This function uses a consistent hashing algorithm. This means the same
    /// user ID will always be assigned to the same variant, which is crucial
    /// for a consistent user experience.
    ///
    /// # Arguments
    /// * `user_id` - A unique identifier for the user (e.g., a UUID or database ID).
    ///
    /// # Returns
    /// An `Option<&Variant>` containing the assigned variant, or `None` if no
    /// variant could be assigned.
    pub fn assign_user(&self, user_id: &str) -> Option<&Variant> {
        if self.variants.is_empty() {
            return None;
        }

        // 1. Create a consistent hash from the user ID and experiment name.
        //    Including the experiment name ensures the user gets a different
        //    assignment for different experiments (prevents cross-experiment contamination).
        let mut hasher = DefaultHasher::new();
        (user_id, &self.name).hash(&mut hasher);
        let hash = hasher.finish();

        // 2. Normalise the hash to a value between 0.0 and 1.0.
        let assignment_value = (hash as f64) / (u64::MAX as f64);

        // 3. Iterate through variants to find where the user falls.
        let mut cumulative_weight = 0.0;
        for variant in &self.variants {
            cumulative_weight += variant.weight;
            if assignment_value < cumulative_weight {
                return Some(variant);
            }
        }
        
        // Fallback to the last variant in case of floating point inaccuracies.
        self.variants.last()
    }
}