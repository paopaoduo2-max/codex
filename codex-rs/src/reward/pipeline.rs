// SPDX-License-Identifier: MIT

use std::collections::HashMap;
use crate::reward::{Reward, RewardResult};
use crate::task::Task;

#[derive(Debug)]
pub struct RewardPipeline {
    processed_rewards: HashMap<String, RewardResult>,
    task_chain: Vec<Task>,
    current_index: usize,
}

impl RewardPipeline {
    pub fn new() -> Self {
        Self {
            processed_rewards: HashMap::new(),
            task_chain: Vec::new(),
            current_index: 0,
        }
    }

    pub fn emit_reward(&mut self, reward: Reward) -> RewardResult {
        let reward_id = reward.id.clone();

        if let Some(existing_result) = self.processed_rewards.get(&reward_id) {
            return existing_result.clone();
        }

        let result = self.process_reward(reward);
        self.processed_rewards.insert(reward_id, result.clone());

        result
    }

    pub fn advance_chain(&mut self) -> bool {
        if self.current_index < self.task_chain.len() {
            self.current_index += 1;
            true
        } else {
            false
        }
    }

    pub fn chain_next_task(&mut self, task: Task) {
        self.task_chain.push(task);
    }

    pub fn current_task(&self) -> Option<&Task> {
        self.task_chain.get(self.current_index)
    }

    pub fn has_next_task(&self) -> bool {
        self.current_index + 1 < self.task_chain.len()
    }

    pub fn reset_chain(&mut self) {
        self.current_index = 0;
        self.task_chain.clear();
    }

    fn process_reward(&self, reward: Reward) -> RewardResult {
        RewardResult {
            id: reward.id,
            amount: reward.amount,
            status: crate::reward::RewardStatus::Processed,
            timestamp: std::time::SystemTime::now(),
        }
    }

    pub fn get_processed_count(&self) -> usize {
        self.processed_rewards.len()
    }

    pub fn chain_length(&self) -> usize {
        self.task_chain.len()
    }
}

impl Default for RewardPipeline {
    fn default() -> Self {
        Self::new()
    }
}
