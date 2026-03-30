use mollusk_svm::{
    program::{create_program_account_loader_v3, keyed_account_for_system_program},
    Mollusk,
};
use solana_account::Account;
use solana_instruction::{AccountMeta, Instruction};
use solana_pubkey::Pubkey;

const CPI_CALLER_ID: Pubkey = Pubkey::new_from_array([
    102, 25, 48, 80, 239, 159, 156, 160, 156, 234, 130, 5, 9, 19, 39, 243, 46, 73, 147, 46, 32,
    193, 225, 138, 65, 228, 165, 168, 201, 208, 171, 97,
]);

const VAULT_PROGRAM_ID: Pubkey = Pubkey::new_from_array([
    87, 83, 64, 179, 80, 133, 90, 78, 83, 25, 139, 253, 17, 58, 70, 151, 77, 59, 242, 155, 245,
    123, 244, 12, 64, 173, 237, 149, 86, 183, 182, 125,
]);

const PROXY_DEPOSIT_DISC: [u8; 8] = [99, 49, 91, 137, 172, 25, 207, 21];
const VAULT_STATE_DISC: [u8; 8] = [228, 196, 82, 165, 98, 210, 235, 152];
const VAULT_STATE_SPACE: usize = 8 + 32 + 8 + 8 + 8 + 1;

fn make_vault_state_data(authority: &Pubkey, bump: u8) -> Vec<u8> {
    let mut data = Vec::with_capacity(VAULT_STATE_SPACE);
    data.extend_from_slice(&VAULT_STATE_DISC);
    data.extend_from_slice(authority.as_ref());
    data.extend_from_slice(&0u64.to_le_bytes());
    data.extend_from_slice(&0u64.to_le_bytes());
    data.extend_from_slice(&0u64.to_le_bytes());
    data.push(bump);
    data
}

#[test]
fn test_proxy_deposit_cpi() {
    let mut mollusk = Mollusk::new(
        &CPI_CALLER_ID,
        &std::env::var("CPI_CALLER_SO_PATH")
            .unwrap_or_else(|_| "target/deploy/anchor_cpi_caller".to_string()),
    );

    let vault_so_path = std::env::var("ANCHOR_SO_PATH")
        .unwrap_or_else(|_| "../../anchor-vault/target/deploy/anchor_vault".to_string());
    mollusk.add_program(&VAULT_PROGRAM_ID, &vault_so_path);

    let (system_program, system_program_account) = keyed_account_for_system_program();

    let depositor = Pubkey::new_unique();
    let depositor_account = Account::new(10_000_000_000, 0, &system_program);

    let authority = Pubkey::new_unique();
    let authority_account = Account::new(0, 0, &system_program);

    let (vault_state, _vs_bump) =
        Pubkey::find_program_address(&[b"vault_state", authority.as_ref()], &VAULT_PROGRAM_ID);
    let (vault, vault_bump) =
        Pubkey::find_program_address(&[b"vault", authority.as_ref()], &VAULT_PROGRAM_ID);

    let vault_state_data = make_vault_state_data(&authority, vault_bump);
    let rent = mollusk.sysvars.rent.minimum_balance(VAULT_STATE_SPACE);
    let vault_state_account = Account {
        lamports: rent,
        data: vault_state_data,
        owner: VAULT_PROGRAM_ID,
        executable: false,
        rent_epoch: 0,
    };

    let vault_account = Account::new(0, 0, &system_program);

    let vault_program_account = create_program_account_loader_v3(&VAULT_PROGRAM_ID);

    let deposit_amount: u64 = 1_000_000_000;

    let mut data = Vec::with_capacity(16);
    data.extend_from_slice(&PROXY_DEPOSIT_DISC);
    data.extend_from_slice(&deposit_amount.to_le_bytes());

    let ix = Instruction {
        program_id: CPI_CALLER_ID,
        accounts: vec![
            AccountMeta::new(depositor, true),
            AccountMeta::new(vault_state, false),
            AccountMeta::new_readonly(authority, false),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(VAULT_PROGRAM_ID, false),
            AccountMeta::new_readonly(system_program, false),
        ],
        data,
    };

    let result = mollusk.process_instruction(
        &ix,
        &[
            (depositor, depositor_account),
            (vault_state, vault_state_account),
            (authority, authority_account),
            (vault, vault_account),
            (VAULT_PROGRAM_ID, vault_program_account),
            (system_program, system_program_account),
        ],
    );

    assert!(
        result.program_result.is_ok(),
        "proxy_deposit CPI failed: {:?}",
        result.program_result
    );

    let vault_after = result.resulting_accounts[3].1.lamports;
    assert_eq!(vault_after, deposit_amount);

    println!("\n========================================");
    println!(
        "  ANCHOR PROXY DEPOSIT (CPI) CU: {}",
        result.compute_units_consumed
    );
    println!("========================================\n");
}
