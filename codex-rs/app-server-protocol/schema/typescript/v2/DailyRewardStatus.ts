// SPDX-License-Identifier: MIT

import { z } from "zod";

export const DailyRewardStatusSchema = z.object({
  user_id: z.string(),
  last_reward_date: z.string().optional(),
  rewards_claimed_today: z.number().int().min(0).default(0),
  total_daily_rewards: z.number().int().min(0).default(0),
  current_streak: z.number().int().min(0).default(0),
  max_streak: z.number().int().min(0).default(0),
  is_eligible_today: z.boolean().default(true),
  next_reward_available_at: z.string().optional(),
});

export type DailyRewardStatus = z.infer<typeof DailyRewardStatusSchema>;

export const CreateDailyRewardStatusRequestSchema = z.object({
  user_id: z.string(),
});

export type CreateDailyRewardStatusRequest = z.infer<typeof CreateDailyRewardStatusRequestSchema>;

export const UpdateDailyRewardStatusRequestSchema = z.object({
  user_id: z.string(),
  reward_claimed: z.boolean().default(false),
  reset_eligibility: z.boolean().default(false),
});

export type UpdateDailyRewardStatusRequest = z.infer<typeof UpdateDailyRewardStatusRequestSchema>;

export const GetDailyRewardStatusResponseSchema = z.object({
  status: DailyRewardStatusSchema,
  can_claim_reward: z.boolean(),
  hours_until_reset: z.number().min(0).optional(),
});

export type GetDailyRewardStatusResponse = z.infer<typeof GetDailyRewardStatusResponseSchema>;
