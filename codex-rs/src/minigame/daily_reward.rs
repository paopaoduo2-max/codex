// SPDX-License-Identifier: MIT

use chrono::{DateTime, Utc, TimeZone};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyRewardTracker {
    last_reward_dates: HashMap<String, DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct RewardResult {
    pub granted: bool,
    pub next_available: DateTime<Utc>,
}

impl DailyRewardTracker {
    pub fn new() -> Self {
        Self {
            last_reward_dates: HashMap::new(),
        }
    }

    pub fn can_claim_reward(&self, user_id: &str) -> bool {
        match self.last_reward_dates.get(user_id) {
            None => true,
            Some(last_date) => {
                let now = Utc::now();
                let today = now.date_naive();
                let last_reward_date = last_date.date_naive();

                today > last_reward_date
            }
        }
    }

    pub fn claim_reward(&mut self, user_id: &str) -> RewardResult {
        let now = Utc::now();

        if self.can_claim_reward(user_id) {
            self.last_reward_dates.insert(user_id.to_string(), now);

            RewardResult {
                granted: true,
                next_available: self.calculate_next_available(now),
            }
        } else {
            let last_date = self.last_reward_dates[user_id];
            RewardResult {
                granted: false,
                next_available: self.calculate_next_available(last_date),
            }
        }
    }

    pub fn get_next_available_time(&self, user_id: &str) -> DateTime<Utc> {
        match self.last_reward_dates.get(user_id) {
            None => Utc::now(),
            Some(last_date) => self.calculate_next_available(*last_date),
        }
    }

    fn calculate_next_available(&self, from_date: DateTime<Utc>) -> DateTime<Utc> {
        let next_day = from_date.date_naive().succ_opt()
            .unwrap_or(from_date.date_naive());

        Utc.from_utc_datetime(&next_day.and_hms_opt(0, 0, 0).unwrap())
    }

    pub fn reset_user(&mut self, user_id: &str) {
        self.last_reward_dates.remove(user_id);
    }

    pub fn get_last_reward_date(&self, user_id: &str) -> Option<DateTime<Utc>> {
        self.last_reward_dates.get(user_id).copied()
    }
}

impl Default for DailyRewardTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn test_first_time_claim() {
        let mut tracker = DailyRewardTracker::new();
        let result = tracker.claim_reward("user123");

        assert!(result.granted);
        assert!(!tracker.can_claim_reward("user123"));
    }

    #[test]
    fn test_same_day_duplicate_claim() {
        let mut tracker = DailyRewardTracker::new();

        tracker.claim_reward("user123");
        let second_result = tracker.claim_reward("user123");

        assert!(!second_result.granted);
    }

    #[test]
    fn test_next_day_claim() {
        let mut tracker = DailyRewardTracker::new();
        let yesterday = Utc::now() - Duration::days(1);

        tracker.last_reward_dates.insert("user123".to_string(), yesterday);

        assert!(tracker.can_claim_reward("user123"));
        let result = tracker.claim_reward("user123");
        assert!(result.granted);
    }

    #[test]
    fn test_multiple_users() {
        let mut tracker = DailyRewardTracker::new();

        let result1 = tracker.claim_reward("user1");
        let result2 = tracker.claim_reward("user2");

        assert!(result1.granted);
        assert!(result2.granted);

        assert!(!tracker.can_claim_reward("user1"));
        assert!(!tracker.can_claim_reward("user2"));
    }
}
