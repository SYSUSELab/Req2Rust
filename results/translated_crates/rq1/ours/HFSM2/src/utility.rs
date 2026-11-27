pub use crate::*;

use crate::StateId;
use crate::Prong;
use crate::core::FullControl;
use crate::random::Rng;
use crate::core::Core;
use crate::regions::CompositeStrategy;
use crate::state::State;

pub struct UP<U> {
    pub utility: U,
    pub prong: crate::Prong,
}

impl<U: Default> Default for UP<U> {
    fn default() -> Self {
        Self { utility: U::default(), prong: crate::Prong::MAX }
    }
}

fn deep_utility<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
>(
    core: &Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>,
    state_id: StateId,
    accumulated: f64,
    prong: Prong,
) -> (f64, Prong) {
    let my_utility = core.states[state_id].as_ref().map(|boxed| boxed.utility()).unwrap_or(1.0);
    let self_weighted = accumulated * my_utility;
    if let Some(strategy) = core.region_strategy.get(state_id).and_then(|s| s.as_ref()) {
        if let Some(children) = core.children.get(state_id) {
            if !children.is_empty() {
                if matches!(strategy, CompositeStrategy::Orthogonal) {
                    let mut sum = 0.0;
                    for (child_prong, &child_id) in children.iter().enumerate() {
                        crate::log_method!(core.logger, &core.context as *const _ as *const (), child_id, crate::transition::Method::Utility);
                        let (child_utility, _) = deep_utility(core, child_id, 1.0, child_prong as Prong);
                        sum += child_utility;
                    }
                    let count = children.len() as f64;
                    let avg = if count > 0.0 { sum / count } else { 0.0 };
                    return (accumulated * my_utility * avg, prong);
                } else {
                    let mut best: Option<(f64, Prong)> = None;
                    for (child_prong, &child_id) in children.iter().enumerate() {
                        crate::log_method!(core.logger, &core.context as *const _ as *const (), child_id, crate::transition::Method::Utility);
                        let (child_utility, _) = deep_utility(core, child_id, self_weighted, child_prong as Prong);
                        match best {
                            None => best = Some((child_utility, child_prong as Prong)),
                            Some((b, _)) if child_utility >= b => best = Some((child_utility, child_prong as Prong)),
                            _ => {}
                        }
                    }
                    return best.unwrap_or((self_weighted, prong));
                }
            }
        }
    }
    (self_weighted, prong)
}

pub fn utilize_in_core<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
>(
    core: &Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>,
    parent_state_id: StateId,
    children: &[StateId],
) -> usize {
    let parent_utility = core.states[parent_state_id].as_ref().map(|boxed| boxed.utility()).unwrap_or(1.0);
    let mut best: Option<(usize, f64)> = None;
    for (prong_idx, &child_id) in children.iter().enumerate() {
        crate::log_method!(core.logger, &core.context as *const _ as *const (), child_id, crate::transition::Method::Select);
        let (utility, _) = deep_utility(core, child_id, parent_utility, prong_idx as Prong);
        match best {
            None => best = Some((prong_idx, utility)),
            Some((_, best_u)) if utility >= best_u => best = Some((prong_idx, utility)),
            _ => {}
        }
    }
    best.map(|(prong, _)| prong).unwrap_or(0)
}

pub fn randomize_in_core<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
>(
    core: &mut Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>,
    parent_state_id: StateId,
    children: &[StateId],
) -> usize {
    let parent_utility = core.states[parent_state_id].as_ref().map(|boxed| boxed.utility()).unwrap_or(1.0);
    let mut ranks: Vec<f64> = Vec::new();
    let mut weights: Vec<f64> = Vec::new();
    for &child_id in children {
        crate::log_method!(core.logger, &core.context as *const _ as *const (), child_id, crate::transition::Method::Rank);
        crate::log_method!(core.logger, &core.context as *const _ as *const (), child_id, crate::transition::Method::Utility);
        let rank = core.states[child_id].as_ref().map(|boxed| boxed.rank()).unwrap_or(0.0);
        ranks.push(rank);
        let (child_utility, _) = deep_utility(core, child_id, parent_utility, 0);
        weights.push(child_utility);
    }
    let top_rank = ranks.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mut total_utility = 0.0;
    let mut candidates: Vec<(usize, f64)> = Vec::new();
    for (i, (&r, &w)) in ranks.iter().zip(weights.iter()).enumerate() {
        if r >= top_rank {
            total_utility += w;
            candidates.push((i, w));
        }
    }
    if total_utility == 0.0 || candidates.is_empty() { return 0; }
    let random_value = core.rng.as_mut().next_f64();
    let mut cursor = random_value * total_utility;
    for &(i, w) in &candidates {
        if cursor >= w { cursor -= w; } else { return i; }
    }
    candidates[0].0
}

pub fn utilize(control: &mut FullControl) -> Prong { crate::INVALID_PRONG }
pub fn randomize(control: &mut FullControl, rng: &mut dyn Rng) -> Option<Prong> { None }
