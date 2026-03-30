use anchor_lang::prelude::*;
use crate::VaultError;

#[derive(Accounts)]
pub struct GuardedAction<'info> {
    pub signer: Signer<'info>,
}

impl<'info> GuardedAction<'info> {
    pub fn guarded_action(&self) -> Result<()> {
        err!(VaultError::Unauthorized)
    }
}
