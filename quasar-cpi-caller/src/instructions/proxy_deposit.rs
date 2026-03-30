use quasar_lang::prelude::*;
use quasar_lang::cpi::{CpiCall, InstructionAccount};

#[derive(Accounts)]
pub struct ProxyDeposit<'info> {
    pub user: &'info mut Signer,
    #[account(mut)]
    pub vault: &'info mut UncheckedAccount,
    pub system_program: &'info Program<System>,
    pub vault_program: &'info Program<crate::VaultProgramId>,
}

impl<'info> ProxyDeposit<'info> {
    #[inline(always)]
    pub fn proxy_deposit(&self, amount: u64) -> Result<(), ProgramError> {
        let vault_program = self.vault_program.to_account_view();
        let user = self.user.to_account_view();
        let vault = self.vault.to_account_view();
        let system_program = self.system_program.to_account_view();

        let mut data = [0u8; 9];
        data[0] = 0; // deposit discriminator
        data[1..9].copy_from_slice(&amount.to_le_bytes());

        CpiCall::<3, 9>::new(
            vault_program.address(),
            [
                InstructionAccount::writable_signer(user.address()),
                InstructionAccount::writable(vault.address()),
                InstructionAccount::readonly(system_program.address()),
            ],
            [user, vault, system_program],
            data,
        )
        .invoke()
    }
}
