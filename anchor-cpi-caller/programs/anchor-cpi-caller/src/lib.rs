use anchor_lang::prelude::*;

mod instructions;
use instructions::*;
#[cfg(test)]
mod tests;

declare_id!("7sYs1VoFexQwLm4WzzHJwxzz3jc7nW8nZkFt64mJykSU");

#[program]
pub mod anchor_cpi_caller {
    use super::*;

    /// Proxy deposit: this program calls the vault program's deposit instruction via CPI.
    /// Demonstrates cross-program invocation from one Anchor program to another.
    pub fn proxy_deposit(ctx: Context<ProxyDeposit>, amount: u64) -> Result<()> {
        ctx.accounts.proxy_deposit(amount)
    }
}
