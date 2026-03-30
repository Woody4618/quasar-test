use anchor_lang::prelude::*;
use crate::VaultState;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + VaultState::INIT_SPACE,
        seeds = [b"vault_state", authority.key().as_ref()],
        bump,
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [b"vault", authority.key().as_ref()],
        bump,
    )]
    /// CHECK: PDA used as SOL vault
    pub vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> Initialize<'info> {
    pub fn initialize(&mut self, bumps: &InitializeBumps) -> Result<()> {
        self.vault_state.set_inner(VaultState {
            authority: self.authority.key(),
            total_deposited: 0,
            total_withdrawn: 0,
            deposit_count: 0,
            bump: bumps.vault,
        });
        Ok(())
    }
}
