use anchor_lang::prelude::*;

mod instructions;
use instructions::*;
#[cfg(test)]
mod tests;

declare_id!("6st6jXFkwxCBqrwkaDBz17S1HwPgVXGFC7p3k5VNTMFa");

#[program]
pub mod anchor_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.initialize(&ctx.bumps)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        ctx.accounts.deposit(amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        ctx.accounts.withdraw(amount)
    }

    pub fn guarded_action(ctx: Context<GuardedAction>) -> Result<()> {
        ctx.accounts.guarded_action()
    }
}

#[error_code]
pub enum VaultError {
    #[msg("Insufficient funds for withdrawal")]
    InsufficientFunds,
    #[msg("Unauthorized: caller is not the vault authority")]
    Unauthorized,
    #[msg("Deposit amount must be greater than zero")]
    ZeroAmount,
}

#[account]
#[derive(InitSpace)]
pub struct VaultState {
    pub authority: Pubkey,
    pub total_deposited: u64,
    pub total_withdrawn: u64,
    pub deposit_count: u64,
    pub bump: u8,
}
