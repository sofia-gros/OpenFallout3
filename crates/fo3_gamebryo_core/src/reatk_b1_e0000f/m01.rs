//! 0x004e8c70: container weight query.
//! Trace: start 0.0; container present -> changes weight if a changes
//! object exists, else the container's own weight. Actor branch: the
//! player adds its extra weight; any other actor is capped by the cap
//! seam, which the canon evaluates twice in the capping branch (once in
//! the comparison, once in the assignment).

pub struct WeightState {
    pub has_container: bool,
    pub changes_weight: Option<f32>,
    pub container_weight: f32,
    pub is_actor: bool,
    pub is_player: bool,
    pub player_extra_weight: f32,
}

pub fn container_weight(s: &WeightState, cap: &dyn Fn() -> f64) -> f32 {
    let mut result: f32 = 0.0;
    if s.has_container {
        if let Some(w) = s.changes_weight {
            result = w;
        } else {
            result = s.container_weight;
        }
    }
    if s.is_actor {
        if !s.is_player {
            if (result as f64) > cap() {
                result = cap() as f32;
            }
        } else {
            result += s.player_extra_weight;
        }
    }
    result
}
