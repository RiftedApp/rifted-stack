use anchor_lang::prelude::*;
use anchor_spl::{
    token_interface::{burn, transfer_checked, Burn, TransferChecked},
};

pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use errors::ContestError;
use events::*;
use instructions::*;
use state::*;

declare_id!("35UXUBPvYUG5zqnMRfnGduD5WBnQ6qWadW7m3gaaKSD1");

/// Precision scale for fixed-point math (6 decimals)
pub const PRECISION_SCALE: u64 = 1_000_000;
/// Contest phases duration ratios
pub const COMMIT_PHASE_RATIO: u64 = 40; // 40% of duration
pub const REVEAL_PHASE_RATIO: u64 = 30; // 30% of duration
pub const REVIEW_PHASE_RATIO: u64 = 30; // 30% of duration
/// Protocol fee taken on contest funding and permanently burned.
pub const FUNDING_BURN_BPS: u64 = 100; // 1%

#[program]
pub mod rifted_contest {
    use super::*;

    /// Initialize the protocol configuration
    pub fn initialize_protocol(ctx: Context<InitializeProtocol>) -> Result<()> {
        let protocol = &mut ctx.accounts.protocol_config;
        protocol.authority = ctx.accounts.authority.key();
        protocol.contest_count = 0;
        protocol.total_stake_locked = 0;
        protocol.total_rewards_distributed = 0;
        protocol.paused = false;
        protocol.bump = ctx.bumps.protocol_config;

        emit!(ProtocolInitialized {
            authority: protocol.authority,
        });

        Ok(())
    }

    /// Create a new contest
    pub fn create_contest(ctx: Context<CreateContest>, params: ContestParams) -> Result<()> {
        let clock = Clock::get()?;
        
        // Validate params
        require!(params.duration > 0, ContestError::InvalidDuration);
        require!(params.min_stake_amount > 0, ContestError::InvalidStakeAmount);
        require!(params.review_count > 0 && params.review_count <= 10, ContestError::InvalidReviewCount);

        let protocol = &mut ctx.accounts.protocol_config;
        protocol.contest_count = protocol.contest_count.checked_add(1).unwrap();
        let contest_id = protocol.contest_count;

        let contest = &mut ctx.accounts.contest;
        contest.id = contest_id;
        contest.creator = ctx.accounts.creator.key();
        contest.token_mint = ctx.accounts.token_mint.key();
        contest.metadata_uri = params.metadata_uri;
        contest.start_time = clock.unix_timestamp;
        contest.duration = params.duration;
        contest.status = ContestStatus::Active;
        contest.reward_pool = 0;
        contest.participant_count = 0;
        contest.submission_count = 0;
        contest.total_staked = 0;
        contest.min_stake_amount = params.min_stake_amount;
        contest.max_participants = params.max_participants;
        contest.review_count = params.review_count;
        contest.current_join_price = params.min_stake_amount;
        contest.price_increment_bps = params.price_increment_bps;
        // Reputation parameters (scaled by PRECISION_SCALE)
        contest.epsilon_reward = params.epsilon_reward;
        contest.epsilon_slash = params.epsilon_slash;
        contest.alpha = params.alpha;
        contest.beta = params.beta;
        contest.gamma = params.gamma;
        contest.paused = false;
        contest.finalized = false;
        contest.bump = ctx.bumps.contest;
        contest.vault_bump = ctx.bumps.contest_vault;

        emit!(ContestCreated {
            contest_id,
            creator: contest.creator,
            metadata_uri: contest.metadata_uri.clone(),
            duration: contest.duration,
            min_stake_amount: contest.min_stake_amount,
        });

        Ok(())
    }

    /// Fund the contest reward pool
    pub fn fund_reward_pool(ctx: Context<FundRewardPool>, amount: u64) -> Result<()> {
        require!(amount > 0, ContestError::InvalidAmount);
        let decimals = ctx.accounts.token_mint.decimals;
        let burn_amount = amount
            .checked_mul(FUNDING_BURN_BPS)
            .unwrap()
            .checked_div(10_000)
            .unwrap();
        let net_amount = amount.checked_sub(burn_amount).unwrap();

        if net_amount > 0 {
            transfer_checked(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    TransferChecked {
                        from: ctx.accounts.funder_token_account.to_account_info(),
                        mint: ctx.accounts.token_mint.to_account_info(),
                        to: ctx.accounts.contest_vault.to_account_info(),
                        authority: ctx.accounts.funder.to_account_info(),
                    },
                ),
                net_amount,
                decimals,
            )?;
        }

        if burn_amount > 0 {
            burn(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    Burn {
                        mint: ctx.accounts.token_mint.to_account_info(),
                        from: ctx.accounts.funder_token_account.to_account_info(),
                        authority: ctx.accounts.funder.to_account_info(),
                    },
                ),
                burn_amount,
            )?;
        }

        let contest = &mut ctx.accounts.contest;
        contest.reward_pool = contest.reward_pool.checked_add(net_amount).unwrap();

        emit!(RewardPoolFunded {
            contest_id: contest.id,
            funder: ctx.accounts.funder.key(),
            gross_amount: amount,
            burn_amount,
            net_amount,
            total_pool: contest.reward_pool,
        });

        Ok(())
    }

    /// Join a contest as a participant
    pub fn join_contest(ctx: Context<JoinContest>, stake_amount: u64) -> Result<()> {
        let clock = Clock::get()?;
        
        // Validate contest state
        require!(ctx.accounts.contest.status == ContestStatus::Active, ContestError::ContestNotActive);
        require!(!ctx.accounts.contest.paused, ContestError::ContestPaused);
        require!(
            ctx.accounts.contest.get_current_phase(clock.unix_timestamp) == Phase::Commit,
            ContestError::InvalidPhase
        );
        require!(
            stake_amount >= ctx.accounts.contest.current_join_price,
            ContestError::InsufficientStake
        );

        if ctx.accounts.contest.max_participants > 0 {
            require!(
                ctx.accounts.contest.participant_count < ctx.accounts.contest.max_participants,
                ContestError::ContestFull
            );
        }

        // Transfer stake
        transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.user_token_account.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.contest_vault.to_account_info(),
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            stake_amount,
            ctx.accounts.token_mint.decimals,
        )?;

        // Initialize participant account
        let participant = &mut ctx.accounts.participant;
        participant.contest = ctx.accounts.contest.key();
        participant.wallet = ctx.accounts.user.key();
        participant.staked_amount = stake_amount;
        participant.joined_at = clock.unix_timestamp;
        participant.is_active = true;
        participant.trust_score = PRECISION_SCALE; // Start at 1.0
        participant.reputation = 0;
        participant.total_rewards = 0;
        participant.reward_claimed = false;
        participant.is_slashed = false;
        participant.bump = ctx.bumps.participant;

        // Update contest state
        let contest = &mut ctx.accounts.contest;
        contest.participant_count = contest.participant_count.checked_add(1).unwrap();
        contest.total_staked = contest.total_staked.checked_add(stake_amount).unwrap();

        // Update join price (bonding curve)
        if contest.price_increment_bps > 0 {
            let increment = contest
                .current_join_price
                .checked_mul(contest.price_increment_bps as u64)
                .unwrap()
                .checked_div(10000)
                .unwrap();
            contest.current_join_price = contest.current_join_price.checked_add(increment).unwrap();
        }

        emit!(ParticipantJoined {
            contest_id: contest.id,
            participant: participant.wallet,
            stake_amount,
            join_price: contest.current_join_price,
        });

        Ok(())
    }

    /// Leave a contest (only during commit phase, forfeits a portion of stake)
    pub fn leave_contest(ctx: Context<LeaveContest>) -> Result<()> {
        let clock = Clock::get()?;
        let contest = &ctx.accounts.contest;

        require!(contest.status == ContestStatus::Active, ContestError::ContestNotActive);
        require!(
            contest.get_current_phase(clock.unix_timestamp) == Phase::Commit,
            ContestError::InvalidPhase
        );

        let participant = &mut ctx.accounts.participant;
        require!(participant.is_active, ContestError::ParticipantNotActive);

        // Calculate refund (90% of stake, 10% forfeit to pool)
        let forfeit = participant.staked_amount.checked_mul(10).unwrap().checked_div(100).unwrap();
        let refund = participant.staked_amount.checked_sub(forfeit).unwrap();

        let seeds = &[
            b"contest".as_ref(),
            &contest.id.to_le_bytes(),
            &[contest.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        // Transfer refund
        transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.contest_vault.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.user_token_account.to_account_info(),
                    authority: ctx.accounts.contest.to_account_info(),
                },
                signer_seeds,
            ),
            refund,
            ctx.accounts.token_mint.decimals,
        )?;

        participant.is_active = false;

        // Update contest
        let contest = &mut ctx.accounts.contest;
        contest.participant_count = contest.participant_count.saturating_sub(1);
        contest.total_staked = contest.total_staked.saturating_sub(participant.staked_amount);
        contest.reward_pool = contest.reward_pool.checked_add(forfeit).unwrap();

        emit!(ParticipantLeft {
            contest_id: contest.id,
            participant: participant.wallet,
            refund_amount: refund,
            forfeit_amount: forfeit,
        });

        Ok(())
    }

    /// Commit a submission hash (commit phase)
    pub fn commit_submission(ctx: Context<CommitSubmission>, commitment_hash: [u8; 32]) -> Result<()> {
        let clock = Clock::get()?;
        let contest = &ctx.accounts.contest;

        require!(contest.status == ContestStatus::Active, ContestError::ContestNotActive);
        require!(!contest.paused, ContestError::ContestPaused);
        require!(
            contest.get_current_phase(clock.unix_timestamp) == Phase::Commit,
            ContestError::InvalidPhase
        );
        require!(ctx.accounts.participant.is_active, ContestError::ParticipantNotActive);

        let submission = &mut ctx.accounts.submission;
        submission.contest = ctx.accounts.contest.key();
        submission.participant = ctx.accounts.participant.key();
        submission.commitment_hash = commitment_hash;
        submission.committed_at = clock.unix_timestamp;
        submission.revealed = false;
        submission.result_data = String::new();
        submission.attestation = Vec::new();
        submission.aggregated_score = 0;
        submission.review_count = 0;
        submission.bump = ctx.bumps.submission;

        // Update contest submission count
        let contest = &mut ctx.accounts.contest;
        contest.submission_count = contest.submission_count.checked_add(1).unwrap();

        emit!(SubmissionCommitted {
            contest_id: contest.id,
            participant: ctx.accounts.user.key(),
            commitment_hash,
        });

        Ok(())
    }

    /// Reveal a submission (reveal phase)
    pub fn reveal_submission(
        ctx: Context<RevealSubmission>,
        result_data: String,
        attestation: Vec<u8>,
        salt: [u8; 32],
    ) -> Result<()> {
        let clock = Clock::get()?;
        let contest = &ctx.accounts.contest;

        require!(contest.status == ContestStatus::Active, ContestError::ContestNotActive);
        require!(
            contest.get_current_phase(clock.unix_timestamp) == Phase::Reveal,
            ContestError::InvalidPhase
        );

        let submission = &mut ctx.accounts.submission;
        require!(!submission.revealed, ContestError::AlreadyRevealed);

        // Verify commitment
        let mut hasher_data = Vec::new();
        hasher_data.extend_from_slice(result_data.as_bytes());
        hasher_data.extend_from_slice(&attestation);
        hasher_data.extend_from_slice(&salt);
        let computed_hash = anchor_lang::solana_program::keccak::hash(&hasher_data);
        require!(
            computed_hash.0 == submission.commitment_hash,
            ContestError::InvalidCommitment
        );

        submission.revealed = true;
        submission.result_data = result_data.clone();
        submission.attestation = attestation;
        submission.revealed_at = clock.unix_timestamp;

        emit!(SubmissionRevealed {
            contest_id: contest.id,
            participant: ctx.accounts.user.key(),
            result_data,
        });

        Ok(())
    }

    /// Commit a review hash (review phase)
    pub fn commit_review(
        ctx: Context<CommitReview>,
        commitment_hash: [u8; 32],
    ) -> Result<()> {
        let clock = Clock::get()?;
        let contest = &ctx.accounts.contest;

        require!(contest.status == ContestStatus::Active, ContestError::ContestNotActive);
        require!(
            contest.get_current_phase(clock.unix_timestamp) == Phase::Review,
            ContestError::InvalidPhase
        );
        require!(ctx.accounts.reviewer_participant.is_active, ContestError::ParticipantNotActive);
        require!(ctx.accounts.submission.revealed, ContestError::SubmissionNotRevealed);
        require!(
            ctx.accounts.submission.participant != ctx.accounts.reviewer_participant.key(),
            ContestError::SelfReviewNotAllowed
        );

        let review = &mut ctx.accounts.review;
        review.contest = ctx.accounts.contest.key();
        review.submission = ctx.accounts.submission.key();
        review.reviewer = ctx.accounts.reviewer_participant.key();
        review.commitment_hash = commitment_hash;
        review.committed_at = clock.unix_timestamp;
        review.revealed = false;
        review.score = 0;
        review.bump = ctx.bumps.review;

        emit!(ReviewCommitted {
            contest_id: contest.id,
            reviewer: ctx.accounts.reviewer.key(),
            submission: ctx.accounts.submission.key(),
        });

        Ok(())
    }

    /// Reveal a review (review phase)
    pub fn reveal_review(
        ctx: Context<RevealReview>,
        score: u64,
        salt: [u8; 32],
    ) -> Result<()> {
        let clock = Clock::get()?;
        let contest = &ctx.accounts.contest;

        require!(contest.status == ContestStatus::Active, ContestError::ContestNotActive);
        require!(
            contest.get_current_phase(clock.unix_timestamp) == Phase::Review,
            ContestError::InvalidPhase
        );
        require!(score <= PRECISION_SCALE, ContestError::InvalidScore);
        require!(
            ctx.accounts.submission.contest == ctx.accounts.contest.key(),
            ContestError::InvalidPhase
        );

        let review = &mut ctx.accounts.review;
        require!(!review.revealed, ContestError::AlreadyRevealed);
        require!(review.contest == ctx.accounts.contest.key(), ContestError::InvalidPhase);
        require!(review.submission == ctx.accounts.submission.key(), ContestError::InvalidPhase);
        require!(
            review.reviewer == ctx.accounts.reviewer_participant.key(),
            ContestError::InvalidPhase
        );

        // Verify commitment
        let mut hasher_data = Vec::new();
        hasher_data.extend_from_slice(&score.to_le_bytes());
        hasher_data.extend_from_slice(&salt);
        let computed_hash = anchor_lang::solana_program::keccak::hash(&hasher_data);
        require!(
            computed_hash.0 == review.commitment_hash,
            ContestError::InvalidCommitment
        );

        review.revealed = true;
        review.score = score;
        review.revealed_at = clock.unix_timestamp;

        // Update submission's aggregated score
        let submission = &mut ctx.accounts.submission;
        let reviewer_trust = ctx.accounts.reviewer_participant.trust_score;
        let weighted_score = score.checked_mul(reviewer_trust).unwrap().checked_div(PRECISION_SCALE).unwrap();
        submission.aggregated_score = submission
            .aggregated_score
            .checked_add(weighted_score)
            .unwrap();
        submission.review_count = submission.review_count.checked_add(1).unwrap();

        emit!(ReviewRevealed {
            contest_id: contest.id,
            reviewer: ctx.accounts.reviewer.key(),
            submission: ctx.accounts.submission.key(),
            score,
        });

        Ok(())
    }

    /// Finalize a contest and distribute rewards
    pub fn finalize_contest(ctx: Context<FinalizeContest>) -> Result<()> {
        let clock = Clock::get()?;
        
        require!(ctx.accounts.contest.status == ContestStatus::Active, ContestError::ContestNotActive);
        require!(!ctx.accounts.contest.finalized, ContestError::AlreadyFinalized);
        require!(
            clock.unix_timestamp >= ctx.accounts.contest.start_time + ctx.accounts.contest.duration as i64,
            ContestError::ContestNotEnded
        );

        let contest = &mut ctx.accounts.contest;
        contest.status = ContestStatus::Finalized;
        contest.finalized = true;

        emit!(ContestFinalized {
            contest_id: contest.id,
            total_participants: contest.participant_count,
            total_submissions: contest.submission_count,
            reward_pool: contest.reward_pool,
        });

        Ok(())
    }

    /// Claim rewards as a winner
    pub fn claim_reward(ctx: Context<ClaimReward>) -> Result<()> {
        let contest = &ctx.accounts.contest;
        require!(contest.finalized, ContestError::ContestNotFinalized);
        
        let participant = &mut ctx.accounts.participant;
        require!(participant.is_active, ContestError::ParticipantNotActive);
        require!(!participant.is_slashed, ContestError::ParticipantSlashed);
        require!(!participant.reward_claimed, ContestError::RewardAlreadyClaimed);

        let submission = &ctx.accounts.submission;
        require!(submission.revealed, ContestError::SubmissionNotRevealed);
        require!(submission.review_count > 0, ContestError::NoReviews);

        // Calculate reward based on normalized score and trust
        let avg_score = submission
            .aggregated_score
            .checked_div(submission.review_count as u64)
            .unwrap();
        
        // Simple reward calculation: (avg_score / PRECISION_SCALE) * (reward_pool / participant_count)
        let base_reward = contest
            .reward_pool
            .checked_div(contest.participant_count as u64)
            .unwrap();
        let reward = base_reward
            .checked_mul(avg_score)
            .unwrap()
            .checked_div(PRECISION_SCALE)
            .unwrap();

        require!(reward > 0, ContestError::NoRewardAvailable);

        // Transfer reward
        let seeds = &[
            b"contest".as_ref(),
            &contest.id.to_le_bytes(),
            &[contest.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.contest_vault.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.user_token_account.to_account_info(),
                    authority: ctx.accounts.contest.to_account_info(),
                },
                signer_seeds,
            ),
            reward,
            ctx.accounts.token_mint.decimals,
        )?;

        participant.total_rewards = participant.total_rewards.checked_add(reward).unwrap();
        participant.reward_claimed = true;

        emit!(RewardClaimed {
            contest_id: contest.id,
            participant: participant.wallet,
            amount: reward,
            score: avg_score,
        });

        Ok(())
    }

    /// Withdraw stake after contest ends
    pub fn withdraw_stake(ctx: Context<WithdrawStake>) -> Result<()> {
        let contest = &ctx.accounts.contest;
        require!(contest.finalized, ContestError::ContestNotFinalized);

        let participant = &mut ctx.accounts.participant;
        require!(participant.is_active, ContestError::ParticipantNotActive);
        require!(!participant.is_slashed, ContestError::ParticipantSlashed);
        require!(participant.staked_amount > 0, ContestError::NoStakeToWithdraw);

        let amount = participant.staked_amount;

        let seeds = &[
            b"contest".as_ref(),
            &contest.id.to_le_bytes(),
            &[contest.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.contest_vault.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.user_token_account.to_account_info(),
                    authority: ctx.accounts.contest.to_account_info(),
                },
                signer_seeds,
            ),
            amount,
            ctx.accounts.token_mint.decimals,
        )?;

        participant.staked_amount = 0;

        emit!(StakeWithdrawn {
            contest_id: contest.id,
            participant: participant.wallet,
            amount,
        });

        Ok(())
    }

    /// Slash a malicious participant (authority only)
    pub fn slash_participant(ctx: Context<SlashParticipant>, slash_percentage: u8) -> Result<()> {
        require!(slash_percentage > 0 && slash_percentage <= 100, ContestError::InvalidSlashPercentage);

        let participant = &mut ctx.accounts.participant;
        require!(!participant.is_slashed, ContestError::AlreadySlashed);

        let slash_amount = participant
            .staked_amount
            .checked_mul(slash_percentage as u64)
            .unwrap()
            .checked_div(100)
            .unwrap();

        participant.is_slashed = true;
        participant.staked_amount = participant.staked_amount.saturating_sub(slash_amount);

        // The slashed amount stays in the vault to be redistributed to honest participants
        let contest = &mut ctx.accounts.contest;
        contest.reward_pool = contest.reward_pool.checked_add(slash_amount).unwrap();

        emit!(ParticipantSlashed {
            contest_id: contest.id,
            participant: participant.wallet,
            slash_amount,
            slash_percentage,
        });

        Ok(())
    }

    /// Pause a contest (authority only)
    pub fn pause_contest(ctx: Context<ContestAdminAction>) -> Result<()> {
        let contest = &mut ctx.accounts.contest;
        require!(!contest.paused, ContestError::AlreadyPaused);
        contest.paused = true;

        emit!(ContestPaused {
            contest_id: contest.id,
            paused_by: ctx.accounts.authority.key(),
        });

        Ok(())
    }

    /// Unpause a contest (authority only)
    pub fn unpause_contest(ctx: Context<ContestAdminAction>) -> Result<()> {
        let contest = &mut ctx.accounts.contest;
        require!(contest.paused, ContestError::NotPaused);
        contest.paused = false;

        emit!(ContestUnpaused {
            contest_id: contest.id,
            unpaused_by: ctx.accounts.authority.key(),
        });

        Ok(())
    }

    /// Cancel a contest and refund all participants (authority only)
    pub fn cancel_contest(ctx: Context<CancelContest>) -> Result<()> {
        let contest = &mut ctx.accounts.contest;
        require!(contest.status == ContestStatus::Active, ContestError::ContestNotActive);

        contest.status = ContestStatus::Cancelled;

        emit!(ContestCancelled {
            contest_id: contest.id,
            cancelled_by: ctx.accounts.authority.key(),
        });

        Ok(())
    }

    /// Claim refund after contest cancellation
    pub fn claim_refund(ctx: Context<ClaimRefund>) -> Result<()> {
        let contest = &ctx.accounts.contest;
        require!(contest.status == ContestStatus::Cancelled, ContestError::ContestNotCancelled);

        let participant = &mut ctx.accounts.participant;
        require!(participant.is_active, ContestError::ParticipantNotActive);
        require!(participant.staked_amount > 0, ContestError::NoStakeToWithdraw);

        let amount = participant.staked_amount;

        let seeds = &[
            b"contest".as_ref(),
            &contest.id.to_le_bytes(),
            &[contest.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.contest_vault.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.user_token_account.to_account_info(),
                    authority: ctx.accounts.contest.to_account_info(),
                },
                signer_seeds,
            ),
            amount,
            ctx.accounts.token_mint.decimals,
        )?;

        participant.staked_amount = 0;
        participant.is_active = false;

        emit!(RefundClaimed {
            contest_id: contest.id,
            participant: participant.wallet,
            amount,
        });

        Ok(())
    }
}
