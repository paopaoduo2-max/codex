// SPDX-License-Identifier: MIT

//! Reward system module for managing task chains and reward distribution.

pub mod pipeline;
pub mod types;
pub mod manager;

pub use pipeline::RewardPipeline;
pub use types::{RewardType, TaskChain, RewardResult, ChainStatus};
pub use manager::RewardManager;

use crate::error::CodexResult;

/// Initialize the reward system with default configuration.
pub fn init_reward_system() -> CodexResult<RewardManager> {
    RewardManager::new()
}

/// Validate reward chain continuity for a given task sequence.
pub fn validate_chain_continuity(chain: &TaskChain) -> bool {
    chain.is_continuous() && chain.has_valid_links()
}
