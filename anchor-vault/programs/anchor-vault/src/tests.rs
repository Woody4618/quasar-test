use mollusk_svm::{program::keyed_account_for_system_program, Mollusk};
use solana_account::Account;
use solana_instruction::{AccountMeta, Instruction};
use solana_pubkey::Pubkey;

const PROGRAM_ID: Pubkey = Pubkey::new_from_array([
    87, 83, 64, 179, 80, 133, 90, 78, 83, 25, 139, 253, 17, 58, 70, 151, 77, 59, 242, 155, 245,
    123, 244, 12, 64, 173, 237, 149, 86, 183, 182, 125,
]);

const INIT_DISC: [u8; 8] = [175, 175, 109, 31, 13, 152, 155, 237];
const DEPOSIT_DISC: [u8; 8] = [242, 35, 198, 137, 82, 225, 242, 182];
const WITHDRAW_DISC: [u8; 8] = [183, 18, 70, 156, 148, 109, 161, 34];
const VAULT_STATE_DISC: [u8; 8] = [228, 196, 82, 165, 98, 210, 235, 152];

const VAULT_STATE_SPACE: usize = 8 + 32 + 8 + 8 + 8 + 1; // disc + authority + 3x u64 + bump

fn setup() -> Mollusk {
    let so_path = std::env::var("ANCHOR_SO_PATH")
        .unwrap_or_else(|_| "target/deploy/anchor_vault".to_string());
    Mollusk::new(&PROGRAM_ID, &so_path)
}

fn make_vault_state_data(authority: &Pubkey, bump: u8) -> Vec<u8> {
    let mut data = Vec::with_capacity(VAULT_STATE_SPACE);
    data.extend_from_slice(&VAULT_STATE_DISC);
    data.extend_from_slice(authority.as_ref());
    data.extend_from_slice(&0u64.to_le_bytes()); // total_deposited
    data.extend_from_slice(&0u64.to_le_bytes()); // total_withdrawn
    data.extend_from_slice(&0u64.to_le_bytes()); // deposit_count
    data.push(bump);
    data
}

fn make_initialize_ix(
    authority: &Pubkey,
    vault_state: &Pubkey,
    vault: &Pubkey,
    system_program: &Pubkey,
) -> Instruction {
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*authority, true),
            AccountMeta::new(*vault_state, false),
            AccountMeta::new(*vault, false),
            AccountMeta::new_readonly(*system_program, false),
        ],
        data: INIT_DISC.to_vec(),
    }
}

fn make_deposit_ix(
    depositor: &Pubkey,
    vault_state: &Pubkey,
    authority: &Pubkey,
    vault: &Pubkey,
    system_program: &Pubkey,
    amount: u64,
) -> Instruction {
    let mut data = Vec::with_capacity(16);
    data.extend_from_slice(&DEPOSIT_DISC);
    data.extend_from_slice(&amount.to_le_bytes());
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*depositor, true),
            AccountMeta::new(*vault_state, false),
            AccountMeta::new_readonly(*authority, false),
            AccountMeta::new(*vault, false),
            AccountMeta::new_readonly(*system_program, false),
        ],
        data,
    }
}

fn make_withdraw_ix(
    authority: &Pubkey,
    vault_state: &Pubkey,
    vault: &Pubkey,
    amount: u64,
) -> Instruction {
    let mut data = Vec::with_capacity(16);
    data.extend_from_slice(&WITHDRAW_DISC);
    data.extend_from_slice(&amount.to_le_bytes());
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*authority, true),
            AccountMeta::new(*vault_state, false),
            AccountMeta::new(*vault, false),
        ],
        data,
    }
}

#[test]
fn test_initialize() {
    let mollusk = setup();

    let (system_program, system_program_account) = keyed_account_for_system_program();

    let authority = Pubkey::new_unique();
    let authority_account = Account::new(10_000_000_000, 0, &system_program);

    let (vault_state, _vs_bump) =
        Pubkey::find_program_address(&[b"vault_state", authority.as_ref()], &PROGRAM_ID);
    let vault_state_account = Account::new(0, 0, &system_program);

    let (vault, _vault_bump) =
        Pubkey::find_program_address(&[b"vault", authority.as_ref()], &PROGRAM_ID);
    let vault_account = Account::new(0, 0, &system_program);

    let ix = make_initialize_ix(&authority, &vault_state, &vault, &system_program);

    let result = mollusk.process_instruction(
        &ix,
        &[
            (authority, authority_account),
            (vault_state, vault_state_account),
            (vault, vault_account),
            (system_program, system_program_account),
        ],
    );

    assert!(
        result.program_result.is_ok(),
        "initialize failed: {:?}",
        result.program_result
    );

    println!("\n========================================");
    println!("  ANCHOR INITIALIZE CU: {}", result.compute_units_consumed);
    println!("========================================\n");
}

#[test]
fn test_deposit() {
    let mollusk = setup();

    let (system_program, system_program_account) = keyed_account_for_system_program();

    let authority = Pubkey::new_unique();
    let authority_account = Account::new(10_000_000_000, 0, &system_program);

    let (vault_state, _vs_bump) =
        Pubkey::find_program_address(&[b"vault_state", authority.as_ref()], &PROGRAM_ID);

    let (vault, vault_bump) =
        Pubkey::find_program_address(&[b"vault", authority.as_ref()], &PROGRAM_ID);
    let vault_account = Account::new(0, 0, &system_program);

    let vault_state_data = make_vault_state_data(&authority, vault_bump);
    let rent = mollusk.sysvars.rent.minimum_balance(VAULT_STATE_SPACE);
    let vault_state_account = Account {
        lamports: rent,
        data: vault_state_data,
        owner: PROGRAM_ID,
        executable: false,
        rent_epoch: 0,
    };

    let deposit_amount: u64 = 1_000_000_000;

    let ix = make_deposit_ix(
        &authority,
        &vault_state,
        &authority,
        &vault,
        &system_program,
        deposit_amount,
    );

    let result = mollusk.process_instruction(
        &ix,
        &[
            (authority, authority_account.clone()),
            (vault_state, vault_state_account),
            (authority, authority_account),
            (vault, vault_account.clone()),
            (system_program, system_program_account),
        ],
    );

    assert!(
        result.program_result.is_ok(),
        "deposit failed: {:?}",
        result.program_result
    );

    println!("\n========================================");
    println!("  ANCHOR DEPOSIT CU: {}", result.compute_units_consumed);
    println!("========================================\n");
}

#[test]
fn test_withdraw() {
    let mollusk = setup();

    let (system_program, system_program_account) = keyed_account_for_system_program();

    let authority = Pubkey::new_unique();
    let authority_account = Account::new(10_000_000_000, 0, &system_program);

    let (vault_state, _vs_bump) =
        Pubkey::find_program_address(&[b"vault_state", authority.as_ref()], &PROGRAM_ID);

    let (vault, vault_bump) =
        Pubkey::find_program_address(&[b"vault", authority.as_ref()], &PROGRAM_ID);

    let vault_state_data = make_vault_state_data(&authority, vault_bump);
    let rent = mollusk.sysvars.rent.minimum_balance(VAULT_STATE_SPACE);
    let vault_state_account = Account {
        lamports: rent,
        data: vault_state_data,
        owner: PROGRAM_ID,
        executable: false,
        rent_epoch: 0,
    };

    let vault_balance: u64 = 5_000_000_000;
    let vault_account = Account::new(vault_balance, 0, &PROGRAM_ID);

    let withdraw_amount: u64 = 1_000_000_000;

    let ix = make_withdraw_ix(&authority, &vault_state, &vault, withdraw_amount);

    let result = mollusk.process_instruction(
        &ix,
        &[
            (authority, authority_account),
            (vault_state, vault_state_account),
            (vault, vault_account),
        ],
    );

    assert!(
        result.program_result.is_ok(),
        "withdraw failed: {:?}",
        result.program_result
    );

    let authority_final = result.resulting_accounts[0].1.lamports;
    let vault_final = result.resulting_accounts[2].1.lamports;

    assert_eq!(vault_final, vault_balance - withdraw_amount);
    assert_eq!(authority_final, 10_000_000_000 + withdraw_amount);

    println!("\n========================================");
    println!("  ANCHOR WITHDRAW CU: {}", result.compute_units_consumed);
    println!("========================================\n");
}
