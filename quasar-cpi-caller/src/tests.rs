extern crate std;
extern crate alloc;
use {
    alloc::string::ToString,
    crate::idl_client::{CallAnchorFailInstruction, ProxyDepositInstruction},
    mollusk_svm::{
        program::{create_program_account_loader_v3, keyed_account_for_system_program},
        Mollusk,
    },
    solana_account::Account,
    solana_instruction::Instruction,
    solana_pubkey::Pubkey,
    std::println,
};

fn setup() -> Mollusk {
    let so_path = std::env::var("QUASAR_CPI_SO_PATH")
        .unwrap_or_else(|_| "target/deploy/quasar_cpi_caller".to_string());
    Mollusk::new(&crate::ID, &so_path)
}

#[test]
fn test_proxy_deposit_cpi() {
    let mut mollusk = setup();

    let vault_so_path = std::env::var("QUASAR_VAULT_SO_PATH")
        .unwrap_or_else(|_| "../quasar-vault/target/deploy/quasar_vault".to_string());
    mollusk.add_program(&crate::VAULT_PROGRAM_ID, &vault_so_path);

    let (system_program, system_program_account) = keyed_account_for_system_program();

    let user = Pubkey::new_unique();
    let user_account = Account::new(10_000_000_000, 0, &system_program);

    let (vault, _vault_bump) = Pubkey::find_program_address(
        &[b"vault", user.as_ref()],
        &crate::VAULT_PROGRAM_ID,
    );
    let vault_account = Account::new(0, 0, &system_program);

    let vault_program_account = create_program_account_loader_v3(&crate::VAULT_PROGRAM_ID);

    let deposit_amount: u64 = 1_000_000_000;

    let instruction: Instruction = ProxyDepositInstruction {
        user,
        vault,
        system_program,
        vault_program: crate::VAULT_PROGRAM_ID,
        amount: deposit_amount,
    }
    .into();

    let result = mollusk.process_instruction(
        &instruction,
        &[
            (user, user_account.clone()),
            (vault, vault_account),
            (system_program, system_program_account),
            (crate::VAULT_PROGRAM_ID, vault_program_account),
        ],
    );

    assert!(
        result.program_result.is_ok(),
        "proxy_deposit CPI failed: {:?}",
        result.program_result
    );

    let user_after = result.resulting_accounts[0].1.lamports;
    let vault_after = result.resulting_accounts[1].1.lamports;

    assert_eq!(user_after, 10_000_000_000 - deposit_amount);
    assert_eq!(vault_after, deposit_amount);

    println!("\n========================================");
    println!(
        "  QUASAR PROXY DEPOSIT (CPI) CU: {}",
        result.compute_units_consumed
    );
    println!("========================================\n");
}

#[test]
fn test_call_anchor_fail_cpi() {
    let mut mollusk = setup();

    let anchor_vault_so_path = std::env::var("ANCHOR_SO_PATH")
        .unwrap_or_else(|_| "../anchor-vault/target/deploy/anchor_vault".to_string());
    mollusk.add_program(&crate::ANCHOR_VAULT_PROGRAM_ID, &anchor_vault_so_path);

    let user = Pubkey::new_unique();
    let user_account = Account::new(1_000_000_000, 0, &Pubkey::default());

    let anchor_vault_program_account =
        create_program_account_loader_v3(&crate::ANCHOR_VAULT_PROGRAM_ID);

    let instruction: Instruction = CallAnchorFailInstruction {
        user,
        anchor_vault_program: crate::ANCHOR_VAULT_PROGRAM_ID,
    }
    .into();

    let result = mollusk.process_instruction(
        &instruction,
        &[
            (user, user_account),
            (crate::ANCHOR_VAULT_PROGRAM_ID, anchor_vault_program_account),
        ],
    );

    println!("\n========================================");
    println!("  CROSS-FRAMEWORK CPI ERROR LOG TEST");
    println!("========================================");
    println!("  Program result: {:?}", result.program_result);
    println!("  Raw result:     {:?}", result.raw_result);
    println!("  CU consumed:    {}", result.compute_units_consumed);
    println!("  Return data:    {:?}", result.return_data);
    println!("========================================");
    println!("  (See DEBUG logs above for full program invoke/fail trace)");
    println!("========================================\n");
}
