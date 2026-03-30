use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};
use crate::VaultState;

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,

    #[account(
        mut,
        has_one = authority,
    )]
    pub vault_state: Account<'info, VaultState>,

    /// CHECK: validated via vault_state.authority
    pub authority: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [b"vault", authority.key().as_ref()],
        bump = vault_state.bump,
    )]
    /// CHECK: PDA used as SOL vault
    pub vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> Deposit<'info> {
    pub fn deposit(&mut self, amount: u64) -> Result<()> {
        // CPI: transfer SOL from depositor to the vault PDA
        let cpi_accounts = Transfer {
            from: self.depositor.to_account_info(),
            to: self.vault.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(self.system_program.to_account_info(), cpi_accounts);
        transfer(cpi_ctx, amount)?;

        self.vault_state.total_deposited = self.vault_state
            .total_deposited
            .checked_add(amount)
            .unwrap();
        self.vault_state.deposit_count = self.vault_state
            .deposit_count
            .checked_add(1)
            .unwrap();

        msg!("Deposit successful");
        Ok(())
    }
}
