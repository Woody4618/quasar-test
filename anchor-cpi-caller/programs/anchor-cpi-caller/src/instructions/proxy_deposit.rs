use anchor_lang::prelude::*;
use anchor_vault::cpi::accounts::Deposit as VaultDeposit;
use anchor_vault::program::AnchorVault;

/// Demonstrates Cross-Program Invocation (CPI) from one Anchor program to another.
///
/// This program acts as a "proxy" — it receives a deposit request and forwards it
/// to the vault program via CPI. Anchor generates typed CPI helpers when you
/// enable the `cpi` feature on the target program's crate.
#[derive(Accounts)]
pub struct ProxyDeposit<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,

    /// CHECK: vault state passed through to vault program
    #[account(mut)]
    pub vault_state: UncheckedAccount<'info>,

    /// CHECK: authority passed through to vault program
    pub authority: UncheckedAccount<'info>,

    /// CHECK: vault PDA passed through to vault program
    #[account(mut)]
    pub vault: UncheckedAccount<'info>,

    pub vault_program: Program<'info, AnchorVault>,
    pub system_program: Program<'info, System>,
}

impl<'info> ProxyDeposit<'info> {
    pub fn proxy_deposit(&self, amount: u64) -> Result<()> {
        msg!("CPI caller: proxying deposit to vault program");

        let cpi_accounts = VaultDeposit {
            depositor: self.depositor.to_account_info(),
            vault_state: self.vault_state.to_account_info(),
            authority: self.authority.to_account_info(),
            vault: self.vault.to_account_info(),
            system_program: self.system_program.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(
            self.vault_program.to_account_info(),
            cpi_accounts,
        );

        anchor_vault::cpi::deposit(cpi_ctx, amount)?;

        msg!("CPI caller: deposit proxy complete");
        Ok(())
    }
}
