// SPDX-License-Identifier: MIT

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc, NaiveDate};

pub mod config;
pub mod types;
pub mod rewards;

use crate::storage::Storage;
use crate::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinigameSession {
    pub user_id: String,
    pub game_type: String,
    pub score: u32,
    pub completed_at: DateTime<Utc>,
    pub reward_claimed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyRewardTracker {
    pub user_id: String,
    pub last_reward_date: NaiveDate,
    pub reward_count: u32,
}

pub struct MinigameManager {
    storage: Box<dyn Storage>,
    daily_rewards: HashMap<String, DailyRewardTracker>,
}

impl MinigameManager {
    pub fn new(storage: Box<dyn Storage>) -> Self {
        Self {
            storage,
            daily_rewards: HashMap::new(),
        }
    }

    pub async fn complete_minigame(&mut self, user_id: &str, game_type: &str, score: u32) -> Result<MinigameSession> {
        let session = MinigameSession {
            user_id: user_id.to_string(),
            game_type: game_type.to_string(),
            score,
            completed_at: Utc::now(),
            reward_claimed: false,
        };

        self.storage.store_minigame_session(&session).await?;
        Ok(session)
    }

    pub async fn claim_daily_reward(&mut self, user_id: &str) -> Result<Option<rewards::RewardBundle>> {
        let today = Utc::now().date_naive();

        if let Some(tracker) = self.daily_rewards.get(user_id) {
            if tracker.last_reward_date >= today {
                return Ok(None);
            }
        }

        let reward_bundle = rewards::generate_daily_reward();

        let tracker = DailyRewardTracker {
            user_id: user_id.to_string(),
            last_reward_date: today,
            reward_count: self.daily_rewards.get(user_id)
                .map(|t| t.reward_count + 1)
                .unwrap_or(1),
        };

        self.daily_rewards.insert(user_id.to_string(), tracker.clone());
        self.storage.store_daily_reward_tracker(&tracker).await?;

        Ok(Some(reward_bundle))
    }

    pub async fn can_claim_reward(&self, user_id: &str) -> bool {
        let today = Utc::now().date_naive();

        match self.daily_rewards.get(user_id) {
            Some(tracker) => tracker.last_reward_date < today,
            None => true,
        }
    }

    pub async fn load_user_progress(&mut self, user_id: &str) -> Result<()> {
        if let Some(tracker) = self.storage.load_daily_reward_tracker(user_id).await? {
            self.daily_rewards.insert(user_id.to_string(), tracker);
        }
        Ok(())
    }

    pub fn get_user_stats(&self, user_id: &str) -> Option<&DailyRewardTracker> {
        self.daily_rewards.get(user_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::MockStorage;
    use chrono::Duration;

    #[tokio::test]
    async fn test_daily_reward_once_per_day() {
        let storage = Box::new(MockStorage::new());
        let mut manager = MinigameManager::new(storage);

        let user_id = "test_user_123";

        let first_reward = manager.claim_daily_reward(user_id).await.unwrap();
        assert!(first_reward.is_some());

        let second_reward = manager.claim_daily_reward(user_id).await.unwrap();
        assert!(second_reward.is_none());
    }

    #[tokio::test]
    async fn test_can_claim_after_day_change() {
        let storage = Box::new(MockStorage::new());
        let mut manager = MinigameManager::new(storage);

        let user_id = "test_user_456";
        let yesterday = Utc::now().date_naive() - Duration::days(1);

        let tracker = DailyRewardTracker {
            user_id: user_id.to_string(),
            last_reward_date: yesterday,
            reward_count: 1,
        };

        manager.daily_rewards.insert(user_id.to_string(), tracker);

        assert!(manager.can_claim_reward(user_id).await);
    }
}
