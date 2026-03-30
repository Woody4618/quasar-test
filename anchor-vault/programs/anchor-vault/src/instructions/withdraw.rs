use anchor_lang::prelude::*;
use crate::VaultState;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        address = vault_state.authority,
    )]
    pub authority: Signer<'info>,

    #[account(
        mut,
        has_one = authority,
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [b"vault", authority.key().as_ref()],
        bump = vault_state.bump,
    )]
    /// CHECK: PDA used as SOL vault
    pub vault: UncheckedAccount<'info>,
}

impl<'info> Withdraw<'info> {
    pub fn withdraw(&mut self, amount: u64) -> Result<()> {
        let vault_lamports = self.vault.lamports();
        require!(vault_lamports >= amount, ErrorCode::InsufficientFunds);

        // Direct lamport transfer from PDA
        self.vault.sub_lamports(amount)?;
        self.authority.add_lamports(amount)?;

        self.vault_state.total_withdrawn = self.vault_state
            .total_withdrawn
            .checked_add(amount)
            .unwrap();

        msg!("Withdrawal successful");
        Ok(())
    }
}

#[error_code]
pub enum ErrorCode {
    #[msg("Insufficient funds in vault")]
    InsufficientFunds,
}
