use anchor_lang::prelude::*;

#[error_code]
pub enum ContestError {
    #[msg("Contest is not active")]
    ContestNotActive,
    #[msg("Contest is paused")]
    ContestPaused,
    #[msg("Invalid contest phase for this operation")]
    InvalidPhase,
    #[msg("Insufficient stake amount")]
    InsufficientStake,
    #[msg("Contest is full")]
    ContestFull,
    #[msg("Participant is not active")]
    ParticipantNotActive,
    #[msg("Submission already revealed")]
    AlreadyRevealed,
    #[msg("Invalid commitment - hash mismatch")]
    InvalidCommitment,
    #[msg("Submission has not been revealed")]
    SubmissionNotRevealed,
    #[msg("Invalid score value")]
    InvalidScore,
    #[msg("Contest not yet ended")]
    ContestNotEnded,
    #[msg("Contest already finalized")]
    AlreadyFinalized,
    #[msg("Contest not finalized")]
    ContestNotFinalized,
    #[msg("No reviews for this submission")]
    NoReviews,
    #[msg("No reward available")]
    NoRewardAvailable,
    #[msg("Reward already claimed")]
    RewardAlreadyClaimed,
    #[msg("No stake to withdraw")]
    NoStakeToWithdraw,
    #[msg("Participant has been slashed")]
    ParticipantSlashed,
    #[msg("Participants cannot review their own submission")]
    SelfReviewNotAllowed,
    #[msg("Invalid slash percentage")]
    InvalidSlashPercentage,
    #[msg("Participant already slashed")]
    AlreadySlashed,
    #[msg("Contest already paused")]
    AlreadyPaused,
    #[msg("Contest not paused")]
    NotPaused,
    #[msg("Contest not cancelled")]
    ContestNotCancelled,
    #[msg("Invalid duration")]
    InvalidDuration,
    #[msg("Invalid stake amount")]
    InvalidStakeAmount,
    #[msg("Invalid review count")]
    InvalidReviewCount,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Not authorized")]
    NotAuthorized,
}
