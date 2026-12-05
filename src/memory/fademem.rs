use chrono::Utc;

pub struct FadeMemConfig {
    pub decay_lambda: f64,
    pub forgetting_threshold: f64,
    pub strengthening_factor: f64,
}

impl Default for FadeMemConfig {
    fn default() -> Self {
        Self {
            decay_lambda: 0.01,
            forgetting_threshold: 0.05,
            strengthening_factor: 1.5,
        }
    }
}

/// Compute the decay score of a memory based on importance, creation time, and access count.
pub fn compute_decay(
    config: &FadeMemConfig,
    importance: f64,
    created_at_timestamp: f64,
    access_count: i64,
) -> f64 {
    let now = Utc::now().timestamp() as f64;
    let age_days = (now - created_at_timestamp) / 86400.0;
    
    let log_factor = (1.0 + access_count as f64).ln();
    
    let mut actual_log = log_factor;
    if actual_log <= 0.0 {
        actual_log = 1.0; 
    }

    importance * (-config.decay_lambda * age_days).exp() * actual_log
}
