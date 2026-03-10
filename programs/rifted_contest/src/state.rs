use anchor_lang::prelude::*;
use crate::{COMMIT_PHASE_RATIO, REVEAL_PHASE_RATIO};

/// Protocol-wide configuration
#[account]
pub struct ProtocolConfig {
    pub authority: Pubkey,
    pub contest_count: u64,
    pub total_stake_locked: u64,
    pub total_rewards_distributed: u64,
    pub paused: bool,
    pub bump: u8,
}

impl ProtocolConfig {
    pub const LEN: usize = 8 + 32 + 8 + 8 + 8 + 1 + 1;
}

/// Contest status enum
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum ContestStatus {
    Active,
    Finalized,
    Cancelled,
}

/// Contest phase enum
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Commit,
    Reveal,
    Review,
    Ended,
}

/// Contest account
#[account]
pub struct Contest {
    pub id: u64,
    pub creator: Pubkey,
    pub token_mint: Pubkey,
    pub metadata_uri: String,
    pub start_time: i64,
    pub duration: u64,
    pub status: ContestStatus,
    pub reward_pool: u64,
    pub participant_count: u32,
    pub submission_count: u32,
    pub total_staked: u64,
    pub min_stake_amount: u64,
    pub max_participants: u32,
    pub review_count: u8,
    pub current_join_price: u64,
    pub price_increment_bps: u16,
    // Reputation parameters
    pub epsilon_reward: u64,
    pub epsilon_slash: u64,
    pub alpha: u64,
    pub beta: u64,
    pub gamma: u64,
    pub paused: bool,
    pub finalized: bool,
    pub bump: u8,
    pub vault_bump: u8,
}

impl Contest {
    pub const LEN: usize = 8 + 8 + 32 + 32 + 256 + 8 + 8 + 1 + 8 + 4 + 4 + 8 + 8 + 4 + 1 + 8 + 2 + 8 + 8 + 8 + 8 + 8 + 1 + 1 + 1 + 1;

    pub fn get_current_phase(&self, current_time: i64) -> Phase {
        let elapsed = current_time.saturating_sub(self.start_time) as u64;
        let commit_end = self.duration * COMMIT_PHASE_RATIO / 100;
        let reveal_end = commit_end + self.duration * REVEAL_PHASE_RATIO / 100;
        
        if elapsed < commit_end {
            Phase::Commit
        } else if elapsed < reveal_end {
            Phase::Reveal
        } else if elapsed < self.duration {
            Phase::Review
        } else {
            Phase::Ended
        }
    }
}

/// Participant account
#[account]
pub struct Participant {
    pub contest: Pubkey,
    pub wallet: Pubkey,
    pub staked_amount: u64,
    pub joined_at: i64,
    pub is_active: bool,
    pub trust_score: u64,
    pub reputation: i64,
    pub total_rewards: u64,
    pub reward_claimed: bool,
    pub is_slashed: bool,
    pub bump: u8,
}

impl Participant {
    pub const LEN: usize = 8 + 32 + 32 + 8 + 8 + 1 + 8 + 8 + 8 + 1 + 1 + 1;
}

/// Submission account
#[account]
pub struct Submission {
    pub contest: Pubkey,
    pub participant: Pubkey,
    pub commitment_hash: [u8; 32],
    pub committed_at: i64,
    pub revealed: bool,
    pub revealed_at: i64,
    pub result_data: String,
    pub attestation: Vec<u8>,
    pub aggregated_score: u64,
    pub review_count: u32,
    pub bump: u8,
}

impl Submission {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 8 + 1 + 8 + 512 + 256 + 8 + 4 + 1;
}

/// Review account
#[account]
pub struct Review {
    pub contest: Pubkey,
    pub submission: Pubkey,
    pub reviewer: Pubkey,
    pub commitment_hash: [u8; 32],
    pub committed_at: i64,
    pub revealed: bool,
    pub revealed_at: i64,
    pub score: u64,
    pub bump: u8,
}

impl Review {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 32 + 8 + 1 + 8 + 8 + 1;
}

/// Parameters for creating a contest
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct ContestParams {
    pub metadata_uri: String,
    pub duration: u64,
    pub min_stake_amount: u64,
    pub max_participants: u32,
    pub review_count: u8,
    pub price_increment_bps: u16,
    pub epsilon_reward: u64,
    pub epsilon_slash: u64,
    pub alpha: u64,
    pub beta: u64,
    pub gamma: u64,
}
