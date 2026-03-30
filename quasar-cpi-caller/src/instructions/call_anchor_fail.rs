use quasar_lang::prelude::*;
use quasar_lang::cpi::{CpiCall, InstructionAccount};

#[derive(Accounts)]
pub struct CallAnchorFail<'info> {
    pub user: &'info Signer,
    pub anchor_vault_program: &'info Program<crate::AnchorVaultProgramId>,
}

impl<'info> CallAnchorFail<'info> {
    #[inline(always)]
    pub fn call_anchor_fail(&self) -> Result<(), ProgramError> {
        let anchor_program = self.anchor_vault_program.to_account_view();
        let user = self.user.to_account_view();

        // Anchor discriminator for guarded_action: sha256("global:guarded_action")[..8]
        let data: [u8; 8] = [38, 140, 12, 101, 190, 105, 237, 140];

        CpiCall::<1, 8>::new(
            anchor_program.address(),
            [InstructionAccount::readonly_signer(user.address())],
            [user],
            data,
        )
        .invoke()
    }
}
