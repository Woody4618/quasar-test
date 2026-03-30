extern crate alloc;

use {
    alloc::vec,
    quasar_lang::prelude::*,
    solana_instruction::{AccountMeta, Instruction},
};

pub struct ProxyDepositInstruction {
    pub user: Address,
    pub vault: Address,
    pub system_program: Address,
    pub vault_program: Address,
    pub amount: u64,
}

impl From<ProxyDepositInstruction> for Instruction {
    fn from(ix: ProxyDepositInstruction) -> Instruction {
        let accounts = vec![
            AccountMeta::new(ix.user, true),
            AccountMeta::new(ix.vault, false),
            AccountMeta::new_readonly(ix.system_program, false),
            AccountMeta::new_readonly(ix.vault_program, false),
        ];
        let mut data = vec![0u8]; // discriminator 0 = proxy_deposit
        data.extend_from_slice(&ix.amount.to_le_bytes());
        Instruction {
            program_id: crate::ID,
            accounts,
            data,
        }
    }
}

pub struct CallAnchorFailInstruction {
    pub user: Address,
    pub anchor_vault_program: Address,
}

impl From<CallAnchorFailInstruction> for Instruction {
    fn from(ix: CallAnchorFailInstruction) -> Instruction {
        let accounts = vec![
            AccountMeta::new_readonly(ix.user, true),
            AccountMeta::new_readonly(ix.anchor_vault_program, false),
        ];
        let data = vec![1u8]; // discriminator 1 = call_anchor_fail
        Instruction {
            program_id: crate::ID,
            accounts,
            data,
        }
    }
}
