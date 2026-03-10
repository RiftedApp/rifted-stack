use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{burn, mint_to, Burn, Mint, MintTo, Token, TokenAccount},
};

declare_id!("5kCioito1CpAxEuqaMAQsyrZ1gt5tQQ8qnKzG3V816gb");

/// Maximum supply cap: 1 billion tokens (with 9 decimals)
pub const MAX_SUPPLY: u64 = 1_000_000_000 * 1_000_000_000;
/// Initial supply minted to deployer: 100 million tokens
pub const INITIAL_SUPPLY: u64 = 100_000_000 * 1_000_000_000;
/// Token decimals (standard for Solana)
pub const TOKEN_DECIMALS: u8 = 9;

#[program]
pub mod rifted_token {
    use super::*;

    /// Initialize the RIFT token mint
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let config = &mut ctx.accounts.token_config;
        config.authority = ctx.accounts.authority.key();
        config.mint = ctx.accounts.mint.key();
        config.total_minted = INITIAL_SUPPLY;
        config.paused = false;
        config.bump = ctx.bumps.token_config;

        // Mint initial supply to deployer
        let seeds = &[b"token-config".as_ref(), &[config.bump]];
        let signer_seeds = &[&seeds[..]];

        mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.deployer_token_account.to_account_info(),
                    authority: ctx.accounts.token_config.to_account_info(),
                },
                signer_seeds,
            ),
            INITIAL_SUPPLY,
        )?;

        emit!(TokenInitialized {
            mint: ctx.accounts.mint.key(),
            authority: ctx.accounts.authority.key(),
            initial_supply: INITIAL_SUPPLY,
        });

        Ok(())
    }

    /// Mint new tokens (only callable by authorized minters)
    pub fn mint_tokens(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
        // Check constraints first
        require!(!ctx.accounts.token_config.paused, RiftedTokenError::TokenPaused);
        require!(
            ctx.accounts.token_config.total_minted.checked_add(amount).unwrap() <= MAX_SUPPLY,
            RiftedTokenError::MaxSupplyExceeded
        );
        require!(ctx.accounts.minter_info.is_active, RiftedTokenError::NotAuthorizedMinter);

        let bump = ctx.accounts.token_config.bump;
        let seeds = &[b"token-config".as_ref(), &[bump]];
        let signer_seeds = &[&seeds[..]];

        // Do the CPI call first
        mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.recipient_token_account.to_account_info(),
                    authority: ctx.accounts.token_config.to_account_info(),
                },
                signer_seeds,
            ),
            amount,
        )?;

        // Update state after CPI
        let config = &mut ctx.accounts.token_config;
        config.total_minted = config.total_minted.checked_add(amount).unwrap();

        emit!(TokensMinted {
            mint: ctx.accounts.mint.key(),
            recipient: ctx.accounts.recipient.key(),
            amount,
            total_minted: config.total_minted,
        });

        Ok(())
    }

    /// Burn tokens from caller's account
    pub fn burn_tokens(ctx: Context<BurnTokens>, amount: u64) -> Result<()> {
        burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint: ctx.accounts.mint.to_account_info(),
                    from: ctx.accounts.token_account.to_account_info(),
                    authority: ctx.accounts.owner.to_account_info(),
                },
            ),
            amount,
        )?;

        emit!(TokensBurned {
            mint: ctx.accounts.mint.key(),
            from: ctx.accounts.owner.key(),
            amount,
        });

        Ok(())
    }

    /// Add a new authorized minter (admin only)
    pub fn add_minter(ctx: Context<ManageMinter>) -> Result<()> {
        let minter_info = &mut ctx.accounts.minter_info;
        minter_info.minter = ctx.accounts.minter.key();
        minter_info.is_active = true;
        minter_info.added_at = Clock::get()?.unix_timestamp;
        minter_info.bump = ctx.bumps.minter_info;

        emit!(MinterAdded {
            minter: ctx.accounts.minter.key(),
            added_by: ctx.accounts.authority.key(),
        });

        Ok(())
    }

    /// Remove an authorized minter (admin only)
    pub fn remove_minter(ctx: Context<RemoveMinter>) -> Result<()> {
        let minter_info = &mut ctx.accounts.minter_info;
        minter_info.is_active = false;

        emit!(MinterRemoved {
            minter: ctx.accounts.minter.key(),
            removed_by: ctx.accounts.authority.key(),
        });

        Ok(())
    }

    /// Pause all minting operations (admin only)
    pub fn pause(ctx: Context<AdminAction>) -> Result<()> {
        let config = &mut ctx.accounts.token_config;
        require!(!config.paused, RiftedTokenError::AlreadyPaused);
        config.paused = true;

        emit!(TokenPaused {
            paused_by: ctx.accounts.authority.key(),
        });

        Ok(())
    }

    /// Resume minting operations (admin only)
    pub fn unpause(ctx: Context<AdminAction>) -> Result<()> {
        let config = &mut ctx.accounts.token_config;
        require!(config.paused, RiftedTokenError::NotPaused);
        config.paused = false;

        emit!(TokenUnpaused {
            unpaused_by: ctx.accounts.authority.key(),
        });

        Ok(())
    }

    /// Transfer admin authority to new address
    pub fn transfer_authority(ctx: Context<TransferAuthority>) -> Result<()> {
        let config = &mut ctx.accounts.token_config;
        let old_authority = config.authority;
        config.authority = ctx.accounts.new_authority.key();

        emit!(AuthorityTransferred {
            old_authority,
            new_authority: ctx.accounts.new_authority.key(),
        });

        Ok(())
    }
}

// ============================================================================
// Account Structures
// ============================================================================

#[account]
pub struct TokenConfig {
    pub authority: Pubkey,
    pub mint: Pubkey,
    pub total_minted: u64,
    pub paused: bool,
    pub bump: u8,
}

impl TokenConfig {
    pub const LEN: usize = 8 + 32 + 32 + 8 + 1 + 1;
}

#[account]
pub struct MinterInfo {
    pub minter: Pubkey,
    pub is_active: bool,
    pub added_at: i64,
    pub bump: u8,
}

impl MinterInfo {
    pub const LEN: usize = 8 + 32 + 1 + 8 + 1;
}

// ============================================================================
// Instruction Contexts
// ============================================================================

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = TokenConfig::LEN,
        seeds = [b"token-config"],
        bump
    )]
    pub token_config: Account<'info, TokenConfig>,

    #[account(
        init,
        payer = authority,
        mint::decimals = TOKEN_DECIMALS,
        mint::authority = token_config,
        mint::freeze_authority = token_config,
        seeds = [b"rift-mint"],
        bump
    )]
    pub mint: Account<'info, Mint>,

    #[account(
        init,
        payer = authority,
        associated_token::mint = mint,
        associated_token::authority = authority
    )]
    pub deployer_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct MintTokens<'info> {
    #[account(mut)]
    pub minter: Signer<'info>,

    #[account(
        mut,
        seeds = [b"token-config"],
        bump
    )]
    pub token_config: Account<'info, TokenConfig>,

    #[account(
        seeds = [b"minter", minter.key().as_ref()],
        bump,
        constraint = minter_info.minter == minter.key() @ RiftedTokenError::NotAuthorizedMinter
    )]
    pub minter_info: Account<'info, MinterInfo>,

    #[account(
        mut,
        seeds = [b"rift-mint"],
        bump
    )]
    pub mint: Account<'info, Mint>,

    /// CHECK: Recipient address
    pub recipient: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = recipient
    )]
    pub recipient_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct BurnTokens<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [b"rift-mint"],
        bump
    )]
    pub mint: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = owner
    )]
    pub token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct ManageMinter<'info> {
    #[account(
        mut,
        constraint = authority.key() == token_config.authority @ RiftedTokenError::NotAuthority
    )]
    pub authority: Signer<'info>,

    #[account(
        seeds = [b"token-config"],
        bump
    )]
    pub token_config: Account<'info, TokenConfig>,

    /// CHECK: The minter being added
    pub minter: UncheckedAccount<'info>,

    #[account(
        init,
        payer = authority,
        space = MinterInfo::LEN,
        seeds = [b"minter", minter.key().as_ref()],
        bump
    )]
    pub minter_info: Account<'info, MinterInfo>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RemoveMinter<'info> {
    #[account(
        constraint = authority.key() == token_config.authority @ RiftedTokenError::NotAuthority
    )]
    pub authority: Signer<'info>,

    #[account(
        seeds = [b"token-config"],
        bump
    )]
    pub token_config: Account<'info, TokenConfig>,

    /// CHECK: The minter being removed
    pub minter: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [b"minter", minter.key().as_ref()],
        bump
    )]
    pub minter_info: Account<'info, MinterInfo>,
}

#[derive(Accounts)]
pub struct AdminAction<'info> {
    #[account(
        constraint = authority.key() == token_config.authority @ RiftedTokenError::NotAuthority
    )]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"token-config"],
        bump
    )]
    pub token_config: Account<'info, TokenConfig>,
}

#[derive(Accounts)]
pub struct TransferAuthority<'info> {
    #[account(
        constraint = authority.key() == token_config.authority @ RiftedTokenError::NotAuthority
    )]
    pub authority: Signer<'info>,

    /// CHECK: New authority address
    pub new_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [b"token-config"],
        bump
    )]
    pub token_config: Account<'info, TokenConfig>,
}

// ============================================================================
// Events
// ============================================================================

#[event]
pub struct TokenInitialized {
    pub mint: Pubkey,
    pub authority: Pubkey,
    pub initial_supply: u64,
}

#[event]
pub struct TokensMinted {
    pub mint: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub total_minted: u64,
}

#[event]
pub struct TokensBurned {
    pub mint: Pubkey,
    pub from: Pubkey,
    pub amount: u64,
}

#[event]
pub struct MinterAdded {
    pub minter: Pubkey,
    pub added_by: Pubkey,
}

#[event]
pub struct MinterRemoved {
    pub minter: Pubkey,
    pub removed_by: Pubkey,
}

#[event]
pub struct TokenPaused {
    pub paused_by: Pubkey,
}

#[event]
pub struct TokenUnpaused {
    pub unpaused_by: Pubkey,
}

#[event]
pub struct AuthorityTransferred {
    pub old_authority: Pubkey,
    pub new_authority: Pubkey,
}

// ============================================================================
// Errors
// ============================================================================

#[error_code]
pub enum RiftedTokenError {
    #[msg("Max supply of 1 billion tokens exceeded")]
    MaxSupplyExceeded,
    #[msg("Not authorized as minter")]
    NotAuthorizedMinter,
    #[msg("Not the token authority")]
    NotAuthority,
    #[msg("Token minting is paused")]
    TokenPaused,
    #[msg("Token is already paused")]
    AlreadyPaused,
    #[msg("Token is not paused")]
    NotPaused,
}
