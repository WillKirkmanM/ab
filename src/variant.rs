/// Represents a single variant in an A/B test.
///
/// # Fields
/// * `name` - The unique identifier for the variant (e.g., "control", "treatment_A").
/// * `weight` - A value from 0.0 to 1.0 representing the portion of traffic
///            this variant should receive. The sum of weights for all variants
///            in an experiment should ideally be 1.0.
#[derive(Debug, Clone)]
pub struct Variant {
    pub name: String,
    pub weight: f64,
}

impl Variant {
    pub fn new(name: &str, weight: f64) -> Self {
        Variant {
            name: name.to_string(),
            weight,
        }
    }
}
