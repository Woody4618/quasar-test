#![no_std]

use quasar_lang::prelude::*;

mod instructions;
use instructions::*;
#[cfg(test)]
mod idl_client;
#[cfg(test)]
mod tests;

declare_id!("52ygtCajxhTGpFVGS9qY4YmQ8JWovkcE4GhyYhUvY6KM");

pub const VAULT_PROGRAM_ID: Address =
    address!("33333333333333333333333333333333333333333333");

pub const ANCHOR_VAULT_PROGRAM_ID: Address =
    address!("6st6jXFkwxCBqrwkaDBz17S1HwPgVXGFC7p3k5VNTMFa");

pub struct VaultProgramId;
impl quasar_lang::traits::Id for VaultProgramId {
    const ID: Address = VAULT_PROGRAM_ID;
}

pub struct AnchorVaultProgramId;
impl quasar_lang::traits::Id for AnchorVaultProgramId {
    const ID: Address = ANCHOR_VAULT_PROGRAM_ID;
}

#[program]
mod quasar_cpi_caller {
    use super::*;

    #[instruction(discriminator = 0)]
    pub fn proxy_deposit(ctx: Ctx<ProxyDeposit>, amount: u64) -> Result<(), ProgramError> {
        ctx.accounts.proxy_deposit(amount)
    }

    #[instruction(discriminator = 1)]
    pub fn call_anchor_fail(ctx: Ctx<CallAnchorFail>) -> Result<(), ProgramError> {
        ctx.accounts.call_anchor_fail()
    }
}
