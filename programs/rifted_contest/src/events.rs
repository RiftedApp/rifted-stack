use anchor_lang::prelude::*;

#[event]
pub struct ProtocolInitialized {
    pub authority: Pubkey,
}

#[event]
pub struct ContestCreated {
    pub contest_id: u64,
    pub creator: Pubkey,
    pub metadata_uri: String,
    pub duration: u64,
    pub min_stake_amount: u64,
}

#[event]
pub struct RewardPoolFunded {
    pub contest_id: u64,
    pub funder: Pubkey,
    pub gross_amount: u64,
    pub burn_amount: u64,
    pub net_amount: u64,
    pub total_pool: u64,
}

#[event]
pub struct ParticipantJoined {
    pub contest_id: u64,
    pub participant: Pubkey,
    pub stake_amount: u64,
    pub join_price: u64,
}

#[event]
pub struct ParticipantLeft {
    pub contest_id: u64,
    pub participant: Pubkey,
    pub refund_amount: u64,
    pub forfeit_amount: u64,
}

#[event]
pub struct SubmissionCommitted {
    pub contest_id: u64,
    pub participant: Pubkey,
    pub commitment_hash: [u8; 32],
}

#[event]
pub struct SubmissionRevealed {
    pub contest_id: u64,
    pub participant: Pubkey,
    pub result_data: String,
}

#[event]
pub struct ReviewCommitted {
    pub contest_id: u64,
    pub reviewer: Pubkey,
    pub submission: Pubkey,
}

#[event]
pub struct ReviewRevealed {
    pub contest_id: u64,
    pub reviewer: Pubkey,
    pub submission: Pubkey,
    pub score: u64,
}

#[event]
pub struct ContestFinalized {
    pub contest_id: u64,
    pub total_participants: u32,
    pub total_submissions: u32,
    pub reward_pool: u64,
}

#[event]
pub struct RewardClaimed {
    pub contest_id: u64,
    pub participant: Pubkey,
    pub amount: u64,
    pub score: u64,
}

#[event]
pub struct StakeWithdrawn {
    pub contest_id: u64,
    pub participant: Pubkey,
    pub amount: u64,
}

#[event]
pub struct ParticipantSlashed {
    pub contest_id: u64,
    pub participant: Pubkey,
    pub slash_amount: u64,
    pub slash_percentage: u8,
}

#[event]
pub struct ContestPaused {
    pub contest_id: u64,
    pub paused_by: Pubkey,
}

#[event]
pub struct ContestUnpaused {
    pub contest_id: u64,
    pub unpaused_by: Pubkey,
}

#[event]
pub struct ContestCancelled {
    pub contest_id: u64,
    pub cancelled_by: Pubkey,
}

#[event]
pub struct RefundClaimed {
    pub contest_id: u64,
    pub participant: Pubkey,
    pub amount: u64,
}
