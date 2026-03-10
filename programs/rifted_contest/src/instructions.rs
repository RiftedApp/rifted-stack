use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};
use crate::state::*;
use crate::errors::ContestError;

#[derive(Accounts)]
pub struct InitializeProtocol<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = ProtocolConfig::LEN,
        seeds = [b"protocol-config"],
        bump
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(params: ContestParams)]
pub struct CreateContest<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        mut,
        seeds = [b"protocol-config"],
        bump = protocol_config.bump
    )]
    pub protocol_config: Account<'info, ProtocolConfig>,

    #[account(
        init,
        payer = creator,
        space = Contest::LEN,
        seeds = [b"contest", (protocol_config.contest_count + 1).to_le_bytes().as_ref()],
        bump
    )]
    pub contest: Account<'info, Contest>,

    #[account(
        init,
        payer = creator,
        token::mint = token_mint,
        token::authority = contest,
        token::token_program = token_program,
        seeds = [b"contest-vault", (protocol_config.contest_count + 1).to_le_bytes().as_ref()],
        bump
    )]
    pub contest_vault: InterfaceAccount<'info, TokenAccount>,

    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct FundRewardPool<'info> {
    #[account(mut)]
    pub funder: Signer<'info>,

    #[account(mut)]
    pub contest: Account<'info, Contest>,

    #[account(
        mut,
        seeds = [b"contest-vault", contest.id.to_le_bytes().as_ref()],
        bump = contest.vault_bump
    )]
    pub contest_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = funder,
        associated_token::token_program = token_program
    )]
    pub funder_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct JoinContest<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub contest: Account<'info, Contest>,

    #[account(
        init,
        payer = user,
        space = Participant::LEN,
        seeds = [b"participant", contest.key().as_ref(), user.key().as_ref()],
        bump
    )]
    pub participant: Account<'info, Participant>,

    #[account(
        mut,
        seeds = [b"contest-vault", contest.id.to_le_bytes().as_ref()],
        bump = contest.vault_bump
    )]
    pub contest_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
        associated_token::token_program = token_program
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct LeaveContest<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub contest: Account<'info, Contest>,

    #[account(
        mut,
        seeds = [b"participant", contest.key().as_ref(), user.key().as_ref()],
        bump = participant.bump,
        constraint = participant.wallet == user.key() @ ContestError::NotAuthorized
    )]
    pub participant: Account<'info, Participant>,

    #[account(
        mut,
        seeds = [b"contest-vault", contest.id.to_le_bytes().as_ref()],
        bump = contest.vault_bump
    )]
    pub contest_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
        associated_token::token_program = token_program
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct CommitSubmission<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub contest: Account<'info, Contest>,

    #[account(
        seeds = [b"participant", contest.key().as_ref(), user.key().as_ref()],
        bump = participant.bump,
        constraint = participant.wallet == user.key() @ ContestError::NotAuthorized
    )]
    pub participant: Account<'info, Participant>,

    #[account(
        init,
        payer = user,
        space = Submission::LEN,
        seeds = [b"submission", contest.key().as_ref(), participant.key().as_ref()],
        bump
    )]
    pub submission: Account<'info, Submission>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RevealSubmission<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub contest: Account<'info, Contest>,

    #[account(
        seeds = [b"participant", contest.key().as_ref(), user.key().as_ref()],
        bump = participant.bump,
        constraint = participant.wallet == user.key() @ ContestError::NotAuthorized
    )]
    pub participant: Account<'info, Participant>,

    #[account(
        mut,
        seeds = [b"submission", contest.key().as_ref(), participant.key().as_ref()],
        bump = submission.bump
    )]
    pub submission: Account<'info, Submission>,
}

#[derive(Accounts)]
pub struct CommitReview<'info> {
    #[account(mut)]
    pub reviewer: Signer<'info>,

    pub contest: Account<'info, Contest>,

    #[account(
        seeds = [b"participant", contest.key().as_ref(), reviewer.key().as_ref()],
        bump = reviewer_participant.bump,
        constraint = reviewer_participant.wallet == reviewer.key() @ ContestError::NotAuthorized
    )]
    pub reviewer_participant: Account<'info, Participant>,

    #[account(
        seeds = [b"submission", contest.key().as_ref(), submission_participant.key().as_ref()],
        bump = submission.bump
    )]
    pub submission: Account<'info, Submission>,

    /// CHECK: The participant who made the submission
    pub submission_participant: UncheckedAccount<'info>,

    #[account(
        init,
        payer = reviewer,
        space = Review::LEN,
        seeds = [b"review", submission.key().as_ref(), reviewer_participant.key().as_ref()],
        bump
    )]
    pub review: Account<'info, Review>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RevealReview<'info> {
    #[account(mut)]
    pub reviewer: Signer<'info>,

    pub contest: Account<'info, Contest>,

    #[account(
        seeds = [b"participant", contest.key().as_ref(), reviewer.key().as_ref()],
        bump = reviewer_participant.bump,
        constraint = reviewer_participant.wallet == reviewer.key() @ ContestError::NotAuthorized
    )]
    pub reviewer_participant: Account<'info, Participant>,

    #[account(mut)]
    pub submission: Account<'info, Submission>,

    #[account(
        mut,
        seeds = [b"review", submission.key().as_ref(), reviewer_participant.key().as_ref()],
        bump = review.bump
    )]
    pub review: Account<'info, Review>,
}

#[derive(Accounts)]
pub struct FinalizeContest<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        constraint = contest.creator == authority.key() @ ContestError::NotAuthorized
    )]
    pub contest: Account<'info, Contest>,
}

#[derive(Accounts)]
pub struct ClaimReward<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub contest: Account<'info, Contest>,

    #[account(
        mut,
        seeds = [b"participant", contest.key().as_ref(), user.key().as_ref()],
        bump = participant.bump,
        constraint = participant.wallet == user.key() @ ContestError::NotAuthorized
    )]
    pub participant: Account<'info, Participant>,

    #[account(
        seeds = [b"submission", contest.key().as_ref(), participant.key().as_ref()],
        bump = submission.bump
    )]
    pub submission: Account<'info, Submission>,

    #[account(
        mut,
        seeds = [b"contest-vault", contest.id.to_le_bytes().as_ref()],
        bump = contest.vault_bump
    )]
    pub contest_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
        associated_token::token_program = token_program
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct WithdrawStake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub contest: Account<'info, Contest>,

    #[account(
        mut,
        seeds = [b"participant", contest.key().as_ref(), user.key().as_ref()],
        bump = participant.bump,
        constraint = participant.wallet == user.key() @ ContestError::NotAuthorized
    )]
    pub participant: Account<'info, Participant>,

    #[account(
        mut,
        seeds = [b"contest-vault", contest.id.to_le_bytes().as_ref()],
        bump = contest.vault_bump
    )]
    pub contest_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
        associated_token::token_program = token_program
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct SlashParticipant<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        constraint = contest.creator == authority.key() @ ContestError::NotAuthorized
    )]
    pub contest: Account<'info, Contest>,

    #[account(
        mut,
        seeds = [b"participant", contest.key().as_ref(), participant_wallet.key().as_ref()],
        bump = participant.bump
    )]
    pub participant: Account<'info, Participant>,

    /// CHECK: The wallet of the participant being slashed
    pub participant_wallet: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ContestAdminAction<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        constraint = contest.creator == authority.key() @ ContestError::NotAuthorized
    )]
    pub contest: Account<'info, Contest>,
}

#[derive(Accounts)]
pub struct CancelContest<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        constraint = contest.creator == authority.key() @ ContestError::NotAuthorized
    )]
    pub contest: Account<'info, Contest>,
}

#[derive(Accounts)]
pub struct ClaimRefund<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub contest: Account<'info, Contest>,

    #[account(
        mut,
        seeds = [b"participant", contest.key().as_ref(), user.key().as_ref()],
        bump = participant.bump,
        constraint = participant.wallet == user.key() @ ContestError::NotAuthorized
    )]
    pub participant: Account<'info, Participant>,

    #[account(
        mut,
        seeds = [b"contest-vault", contest.id.to_le_bytes().as_ref()],
        bump = contest.vault_bump
    )]
    pub contest_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
        associated_token::token_program = token_program
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}
