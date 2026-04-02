# Quasar vs Anchor: Solana Framework Comparison

Side-by-side implementation of the same **vault program** in both **Quasar** (Blueshift) and **Anchor**, demonstrating the differences in developer experience, program size, compute units, and CPI patterns.

## What is Quasar?

[Quasar](https://github.com/blueshift-gg/quasar) is a **zero-copy, zero-allocation** `no_std` Solana program framework by [Blueshift Labs](https://blueshift.gg). It was created by **Dean Little** ([@deanmlittle](https://x.com/deanmlittle)) and **Leonardo Donatacci**.

Key characteristics:
- **`#![no_std]`** — no standard library; by default a global allocator that **panics** on any heap allocation
- **Zero-copy accounts** — pointer-cast directly from the SVM input buffer (no deserialization)
- **Anchor-like DX** — familiar `#[program]`, `#[account]`, `#[derive(Accounts)]` macros
- **Near hand-written CU efficiency** — the generated code compiles down to near-native performance
- **96% program size reduction** vs standard approaches ([source](https://blockchain.news/flashnews/solana-programs-optimized-using-quasar-framework-a-game-changer))
- **Zero-copy dynamic types** — `String<'a, MAX>` and `Vec<'a, T, MAX>` stored inline in account data with a length prefix. No heap, no deserialization. If you genuinely need the heap, enable the `alloc` feature for a bump allocator.
- **Two context types** — `Ctx<T>` is hyper-optimized for fixed account counts. `CtxWithRemaining<T>` adds remaining accounts for CPIs and forwarding. In Anchor, you always pay the remaining-accounts overhead even when you don't need it.

### Anchor → Quasar Rosetta Stone

| Anchor | Quasar |
|--------|--------|
| `Context<T>` | `Ctx<T>` (or `CtxWithRemaining<T>`) |
| `Signer<'info>` | `&'info Signer` |
| `#[account(mut)]` | `&'info mut` in the type |
| `CpiContext::new(...)` | `.transfer(...).invoke()` |
| Auto SHA-256 discriminator (8 bytes) | Explicit `#[instruction(discriminator = N)]` (1 byte) |
| `account.key().as_ref()` in seeds | Field name directly: `seeds = [b"vault", user]` |
| `Account<'info, T>` (owned, Borsh) | `&'info Account<T>` (reference, zero-copy) |
| `Program<'info, System>` | `&'info Program<System>` |

See the full [migration guide](https://quasar-lang.com/docs/getting-started/migrating-from-anchor).

## Project Structure

```
quasar-test/
├── quasar-vault/              # Vault program built with Quasar
│   └── src/
│       ├── lib.rs             # Program entrypoint
│       ├── instructions/
│       │   ├── deposit.rs     # CPI to system program (transfer SOL)
│       │   └── withdraw.rs    # Direct lamport manipulation
│       ├── idl_client.rs      # Manual instruction builders (test)
│       └── tests.rs           # Mollusk-based tests with CU output
│
├── anchor-vault/              # Same vault built with Anchor
│   └── programs/anchor-vault/src/
│       ├── lib.rs             # Program entrypoint + state
│       └── instructions/
│           ├── initialize.rs  # Init vault state + PDA
│           ├── deposit.rs     # CPI to system program (transfer SOL)
│           └── withdraw.rs    # Direct lamport manipulation
│
├── quasar-cpi-caller/         # CPI example: calls quasar-vault via raw CpiCall
│   └── src/
│       ├── lib.rs             # Program entrypoint + VaultProgramId marker
│       ├── instructions/
│       │   └── proxy_deposit.rs  # Stack-allocated CPI via CpiCall<3, 9>
│       └── tests.rs           # Mollusk test (2,667 CU)
│
├── anchor-cpi-caller/         # CPI example: calls anchor-vault via generated CPI
│   └── programs/anchor-cpi-caller/src/
│       ├── lib.rs
│       └── instructions/
│           └── proxy_deposit.rs  # Typed CPI via anchor_vault::cpi
│
└── README.md                  # This file
```

## Building

### Prerequisites

```bash
# Install Solana CLI + BPF toolchain
sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"

# Install Quasar CLI
git clone https://github.com/blueshift-gg/quasar.git
cd quasar && cargo install --path cli

# Install Anchor CLI
cargo install --git https://github.com/coral-xyz/anchor --tag v0.31.1 anchor-cli
```

### Build Quasar Vault

```bash
cd quasar-vault
quasar build
# Or manually: cargo build-sbf
```

### Build Anchor Vault

```bash
cd anchor-vault
anchor build
```

### Run Tests (Quasar)

```bash
cd quasar-vault
quasar build && cargo test-sbf -- --nocapture
```

### Run Tests (Anchor)

```bash
cd anchor-vault
anchor build && anchor test
```

## Code Comparison

### Deposit — CPI to System Program

**Quasar** (1,575 CU) — method-style, zero-copy:
```rust
self.system_program
    .transfer(self.user, self.vault, amount)
    .invoke()
```

**Anchor** — CpiContext pattern:
```rust
let cpi_accounts = Transfer {
    from: self.depositor.to_account_info(),
    to: self.vault.to_account_info(),
};
let cpi_ctx = CpiContext::new(self.system_program.to_account_info(), cpi_accounts);
transfer(cpi_ctx, amount)
```

### Withdraw — Direct Lamport Manipulation

**Quasar** (402 CU) — `set_lamports` on `AccountView`:
```rust
let vault = self.vault.to_account_view();
let user = self.user.to_account_view();
set_lamports(vault, vault.lamports() - amount);
set_lamports(user, user.lamports() + amount);
```

**Anchor** — `sub_lamports` / `add_lamports`:
```rust
self.vault.sub_lamports(amount)?;
self.authority.add_lamports(amount)?;
```

### Accounts Struct

**Quasar** — references, `mut` in the type, field-name seeds:
```rust
#[derive(Accounts)]
pub struct Deposit<'info> {
    pub user: &'info mut Signer,
    #[account(mut, seeds = [b"vault", user], bump)]
    pub vault: &'info mut UncheckedAccount,
    pub system_program: &'info Program<System>,
}
```

**Anchor** — owned wrappers, `mut` as attribute:
```rust
#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,
    #[account(mut, seeds = [b"vault", depositor.key().as_ref()], bump)]
    /// CHECK: PDA used as SOL vault
    pub vault: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}
```

### CPI — Cross-Program Invocation (2,667 CU vs 11,920 CU)

**Quasar** (2,667 CU) — stack-allocated `CpiCall` with const generics:
```rust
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
```

**Anchor** (11,920 CU) — typed CPI via generated code:
```rust
let cpi_accounts = anchor_vault::cpi::accounts::Deposit {
    depositor: self.depositor.to_account_info(),
    vault: self.vault.to_account_info(),
    system_program: self.system_program.to_account_info(),
};
let cpi_ctx = CpiContext::new(self.vault_program.to_account_info(), cpi_accounts);
anchor_vault::cpi::deposit(cpi_ctx, amount)?;
```

## Performance Comparison (Measured)

All numbers measured on this repo's vault programs. Same logic, same machine.

### Program Size

| Metric | Quasar | Anchor | Difference |
|--------|--------|--------|------------|
| Program binary (.so) | **5.9 KB** | **209 KB** | **97.2% smaller** |
| Deploy cost (SOL) | ~0.04 SOL | ~1.46 SOL | **~36x cheaper** |

> Deploy cost estimated at ~7 SOL / MB.

### Compute Units (Measured via Mollusk)

| Instruction | Quasar | Anchor | Savings |
|-------------|--------|--------|---------|
| Deposit (system program CPI) | **1,575 CU** | **5,837 CU** | **73%** |
| Withdraw (direct lamports) | **402 CU** | **3,645 CU** | **89%** |
| Initialize | N/A | **22,295 CU** | — |
| **Program-to-program CPI** (proxy deposit) | **2,667 CU** | **11,920 CU** | **78%** |

> Both measured with identical mollusk-svm tests (`cargo test -- --nocapture`).
> Program-to-program CPI = outer program → vault program → system program (3 programs deep).

### Build Time

| Build type | Quasar | Anchor |
|------------|--------|--------|
| Clean build (first time) | **~9s** | **~12s** |
| Incremental (code change) | **~0.3s** | **~0.6s** |

> Measured with `time quasar build` / `time anchor build`. Quasar has fewer dependencies to compile since it's `no_std`. Incremental builds benefit from both frameworks' dependency caching.

### Why Quasar is Faster

| Factor | Quasar | Anchor |
|--------|--------|--------|
| Account deserialization | **Zero** (pointer-cast from SVM buffer) | Borsh deserialization per account |
| Heap allocations | **Zero** (`no_std`, stack-only) | Uses `BTreeMap`, `Vec`, `String` |
| Discriminator check | Single byte comparison | 8-byte SHA256 prefix comparison |
| CPI overhead | Fixed-size arrays on stack | `AccountInfo` cloning + `Vec` allocations |

1. **Zero-Copy Accounts**: Quasar pointer-casts accounts directly from the SVM input buffer. No deserialization step. Anchor deserializes every account from Borsh on every instruction.

2. **No Heap**: Quasar is `#![no_std]`. Everything lives on the stack. Anchor uses `std` and allocates on the heap for `AccountInfo`, error strings, etc.

3. **Smaller Discriminators**: Quasar uses explicit `u8` discriminators (1 byte). Anchor uses 8-byte SHA256-based discriminators.

4. **CPI Stack Allocation**: Quasar's `CpiCall<const ACCTS, const DATA>` uses const generics to allocate everything on the stack. Anchor creates `Vec<AccountMeta>` on the heap.

5. **Pod Types**: Quasar uses `PodU64`, `PodU128` etc. — plain-old-data types that are directly memory-mapped. No endianness conversion needed on little-endian hosts.

### Why Quasar Binaries Are So Much Smaller

The 97% binary size reduction (5.9 KB vs 209 KB) comes from a cascade of dependencies that `no_std` eliminates entirely:

**What's inside the Anchor binary (209 KB):**

```
┌─────────────── Anchor: 209 KB ───────────────┐
│                                               │
│   std library (fmt, panic, alloc)  ~150 KB    │
│   Borsh serialize/deserialize       ~25 KB    │
│   Heap allocator + Vec/String       ~15 KB    │
│   SPL/CPI support code              ~10 KB    │
│   Account validation + dispatch      ~5 KB    │
│   ──────────────────────────────────────────  │
│   YOUR ACTUAL PROGRAM LOGIC          ~4 KB    │
│                                               │
└───────────────────────────────────────────────┘
```

~98% of the Anchor binary is framework/std overhead. Your vault logic is maybe 4 KB.

**What's inside the Quasar binary (5.9 KB):**

```
┌──── Quasar: 5.9 KB ────┐
│                         │
│  Error table     ~1.5 KB │
│  Validation      ~1.5 KB │
│  Event auth      ~0.5 KB │
│  Entrypoint      ~0.4 KB │
│  ──────────────────────  │
│  YOUR CODE       ~2.0 KB │
│                         │
└─────────────────────────┘
```

~65% is framework overhead — but that overhead is actual security logic (account flag validation, owner checks, error reporting), not string formatting.

**The dependency cascade:**

When Anchor links `std`, it pulls in a web of interconnected code:

- **`std`** → brings the **heap allocator** (because `Vec`, `String`, `BTreeMap` need it)
- **`core::fmt`** → Rust's formatting machinery (~30-50 KB alone). Every `format!()`, every `Display` impl, every panic message
- **Borsh** → serialize/deserialize impls for every account type, which themselves use `Vec` and `String`
- **Panic infrastructure** → unwinding, location tracking, panic hooks

These form a dependency web: `Vec` needs the allocator. `Display` needs `fmt`. Error messages need `String` → needs `Vec` → needs the allocator → comes from `std`. Pull one thread, you get everything.

Quasar cuts at the root: `#![no_std]`. No heap → no allocator. No `String` → no `fmt`. Zero-copy instead of Borsh → no serialization library. The entire web collapses.

**At the assembly level:** A minimal Quasar counter (single `count += 1` instruction) compiles to **207 lines of SBF assembly** at **3.0 KB**. The actual increment is 3 instructions:

```
109:  ldxdw r1, [r3 + 0x59]     // load count
110:  add64 r1, 0x1             // +1
111:  stxdw [r3 + 0x59], r1     // store count
```

Everything else is account validation and the error conversion table (fixed cost, same in every Quasar program). Adding more instructions barely grows the binary — the framework overhead is already paid for.

## The R2 Entrypoint & SIMD-0321

A lot of people are asking: "How is Quasar beating *Pinocchio* on some benchmarks?" Dean Little addressed this directly: Pinocchio is already *so* optimal that the only way to squeeze out more CUs is with **framework-level context**. A framework knows which instruction is running. A library doesn't.

### The nodup technique

In 2024, [@cavemanloverboy](https://x.com/cavemanloverboy) introduced `solana-nostd-entrypoint` with a "nodup" entrypoint — skip borrow-tracking for accounts you know aren't duplicated. Huge CU savings. But the old entrypoint was **global** — one instruction needing dups meant the whole program couldn't use it.

### Register 2 (r2)

Dean's idea: put the instruction data pointer in **register 2** at VM startup (in addition to r1 pointing to serialized input). Now the program can read the discriminator immediately and dispatch per-instruction, enabling safe nodup on instructions that qualify.

[@realbuffalojoe](https://x.com/realbuffalojoe) wrote the SIMD and Agave implementation. The feature is active on testnet and devnet.

### Single u32 flag comparison

With r2, the framework knows at dispatch time exactly how many accounts each instruction expects and what their flags should be. Account flags — signer, writable, executable, duplicate — are packed in 4 contiguous bytes. Instead of four separate checks, Quasar does a **single u32 comparison**:

```
                         ┌─ duplicate (0 or 1)
                         │ ┌─ executable (0 or 1)
                         │ │ ┌─ writable (0 or 1)
                         │ │ │ ┌─ signer (0 or 1)
  account flags byte:  [ D | E | W | S ]   ← 4 bytes per account
```

Signer, mutable, and executable checks come essentially for free.

### Fairness caveat

**SIMD-0321 is not yet on mainnet.** Quasar's CU numbers rely on it. Once it lands, Pinocchio and Anchor v2 can adopt the same per-instruction dispatch. The CU gap will narrow. The binary size gap is structural and won't change (that comes from `no_std`).

Also: our vault is a toy. Real programs with Token-2022 extensions, multiple mints, and remaining accounts will see the gap shrink because the token program CPI dominates your CU budget, not framework overhead.

Anchor v2 will use Pinocchio under the hood, introducing `no_std` to Anchor. You can already use zero-copy in Anchor today via `bytemuck`. So the comparison will get more fair over time.

### Community credits

This was a community effort:
- **[@cavemanloverboy](https://x.com/cavemanloverboy)** — nodup entrypoint (`solana-nostd-entrypoint`)
- **[@realbuffalojoe](https://x.com/realbuffalojoe)** — r2 SIMD-0321 & Agave implementation
- **[@0x_febo](https://x.com/0x_febo)** — Pinocchio (the zero-copy library Quasar builds on)
- **[@alessandrod](https://x.com/alessandrod)** — r2 design input

As Dean put it: *"Enabling an efficient Solana program framework was not just a Blueshift effort. We stand on the shoulders of giants."*

## CPI Patterns

Quasar provides three ways to do cross-program invocations:

### 1. Method-style (built-in programs)

For system program, SPL Token, etc. — call methods directly on the program account:

```rust
self.system_program.transfer(self.user, self.vault, amount).invoke()
self.token_program.mint_to(self.mint, self.to, self.authority, amount).invoke_signed(&[seeds])
```

### 2. `declare_program!` (other Quasar programs)

Reads the IDL at compile time and generates typed CPI functions:

```rust
declare_program!(my_other_program, "IDL_PATH");
```

### 3. Raw `CpiCall` (anything else)

For calling Anchor programs, native programs, or anything without a Quasar IDL. Still stack-allocated:

```rust
CpiCall::<3, 9>::new(
    program_address,
    [account_metas...],
    [account_infos...],
    instruction_data,
).invoke()
```

### SPL Token support

`quasar-spl` provides zero-copy `Account<Token>` and `Account<Mint>`, declarative init attributes, and Interface types for Token-2022 dispatch.

**Limitation:** Token-2022 extension *reading* is not supported yet. The TLV (Type-Length-Value) parsing libraries that decode extensions (transfer fees, metadata pointers, confidential transfers) are `std`-dependent. You can *invoke* T22 via CPI but can't *inspect* extension data from account state.

## Pros & Cons

### Pros

- **97% smaller binaries** — structural, won't change. Cheaper deploys, smaller attack surface.
- **Anchor-familiar DX** — if you know Anchor, you're productive day one.
- **Faster builds** — `no_std` means fewer dependencies, smaller compile times.
- **Built-in CU profiler** — `quasar profile --expand` with delta tracking and live `--watch`. No equivalent in Anchor.
- **CPI ergonomics** — `.transfer().invoke()` is cleaner than `CpiContext`.
- **Seed QOL** — field names in seeds (`seeds = [b"vault", user]`) instead of `.key().as_ref()`.
- **Generate code QOL** — Can add code via cli 
- **Default init space** — calculated automatically from account struct fields.
- **No dependencies** — Way less problems managing dependencies going forward

  

### Cons

- **CU fairness** — some gains come from SIMD-0321 (not yet mainnet). Pinocchio and Anchor v2 will close some of that gap.
- **No-dup defaults** — rejects duplicate accounts for performance. But the authority/payer pattern, two token programs for different mints — duplicates are common in production. You'll reach for `#[account(dup)]` often.
- **Limited T22** — CPI only, no extension reading.
- **No default discriminators** — you must always pick a number manually.
- **Beta** — hasn't been through the audits and production volume of Anchor.
- **Less dynamic data** — For accounts and instruction data you can only have dynamic types at the end


### Who should use it?

**Use Quasar if** you're building a new program, want the smallest binary, and are comfortable with beta software. Great for high-frequency programs where every CU counts — AMMs, order books, liquidation bots.

**Stick with Anchor if** you need production battle-testing, rely on the ecosystem of auditors and tutorials, or heavily use T22 extensions.

## CU Profiling (Quasar)

Quasar ships with a built-in static CU profiler that walks every sBPF instruction and reports per-function cost with delta tracking. See the [CU Profiler docs](https://quasar-lang.com/docs/profiling/cu-profiler).

```bash
cd quasar-vault
quasar profile              # top-5 functions by CU cost
quasar profile --expand     # full function table with bar charts
quasar profile --expand -w  # live watch, re-profiles on file change
```

Actual `--expand` output for the vault (484 static CU):

```
  quasar_vault  484 CU
       441  91.1%  ████████████████████  entrypoint
        43   8.9%  ██░░░░░░░░░░░░░░░░░░  [unknown]
  2 functions, 484 CU total
```

On subsequent runs it shows deltas: green `(-N)` for improvements, red `(+N)` for regressions. Use `--diff <PROGRAM>` to open an interactive flamegraph diff view. Combine `--expand -w` for a live CU dashboard while coding.

> **Note:** This is a static instruction count (every sBPF instruction in the binary = 1 CU). Runtime CU (measured via mollusk) differs because it depends on which code path actually executes.

Builds with debug symbols — quasar profile first runs a build (you saw "Profile build in 1.7s") that keeps DWARF debug info in the ELF binary (normally stripped for deploy).

Walks every sBPF instruction — It then iterates through every instruction in the .text section of the ELF. In the SBF VM, every instruction costs exactly 1 CU, so the count of instructions = the CU cost.

Resolves function names via DWARF — It uses the debug info to map instruction addresses back to function names. That's how it gives you the per-function breakdown (entrypoint: 441, [unknown]: 43). The [unknown] entries are code without debug symbols (like compiler-generated error tables).

Saves a baseline — It stores the profile in target/profile/.last-profile.<program> so on the next run it can show deltas.

## Blueshift Research (Great for Video Content)

Blueshift has published deep technical research relevant to Solana optimization:

### JIT Intrinsics
- [Accelerating the SVM with JIT Intrinsics](https://blueshift.gg/research/accelerating-svm-with-jit-intrinsics) — Unlocking x86 performance without breaking BPF ISA. Key example: `u64` wide multiplication (`u128` result) in a single x86 instruction vs dozens of BPF instructions.

### u128 Math Acceleration
- [Accelerating u128 Math with Libcalls and JIT Intrinsics](https://blueshift.gg/research/accelerating-u128-math-with-libcalls-and-jit-intrinsics) — Delivers **2x faster u128 multiplication** on Solana.

### QuasarSVM
- [quasar-svm](https://github.com/blueshift-gg/quasar-svm) — Lightweight SVM execution engine for local testing without a validator. Available for Rust, Node.js, and Python. Returns logs, compute units, return data, and account diffs.

### sBPF Toolchain
- [blueshift-gg/sbpf](https://github.com/blueshift-gg/sbpf) — Custom BPF toolchain for assembly-level optimizations.

## Key Talking Points for Video

1. **97% smaller programs** — We measured it: same vault program is **5.9 KB in Quasar vs 209 KB in Anchor**. That's 97.2% smaller.

2. **1,575 CU deposit vs ~5,000+ in Anchor** — The system program transfer CPI uses 1,575 compute units. Withdraw is just 402 CU.

3. **Familiar DX** — If you know Anchor, you already know Quasar. Same macro patterns (`#[program]`, `#[derive(Accounts)]`, `#[account]`), just generates much tighter code.

4. **`no_std` by default** — Every Quasar program is `#![no_std]`. No heap allocations. This is the single biggest performance win.

5. **Zero-copy accounts** — Accounts are pointer-cast directly from the SVM input buffer. No Borsh. No copies.

6. **CPI is stack-only** — `CpiCall<const ACCTS, const DATA>` uses const generics. No `Vec`, no heap. Program-to-program CPI: **2,667 CU (Quasar) vs 11,920 CU (Anchor)** — 78% less.

7. **SPL Token support** — `quasar-spl` provides zero-copy SPL Token and Token-2022 types with CPI builders.

8. **Events** — `#[event]` and `emit!()` work like Anchor. `emit_cpi!()` provides spoof-resistant event emission via self-CPI.

9. **Testing** — Uses `mollusk-svm` for fast local testing. Also has `quasar-svm` for in-process execution without a validator.

10. **CU Profiling** — `quasar profile` statically walks every sBPF instruction, gives per-function CU breakdown with deltas, flamegraphs via `--diff`, and live `--watch` mode. See [CU Profiler docs](https://quasar-lang.com/docs/profiling/cu-profiler).

11. **JIT intrinsics** — Blueshift is pushing the boundaries of SVM performance at the VM level with 2x faster u128 multiplication via JIT intrinsics.

## Merkle Tree Benchmarks (from [@avhidotsol](https://x.com/avhidotsol))

Independent benchmarks on a Merkle tree implementation:

| Instruction | Anchor | Quasar | Savings |
|-------------|--------|--------|---------|
| Initialize | 8,294 CU | 1,801 CU | **78% less** |
| Insert | 9,405 CU | 3,676 CU | **61% less** |
| Verify | 5,426 CU | 3,218 CU | **41% less** |

## Cross-Framework CPI Error Logs

We tested Quasar calling an Anchor program that always throws a custom error. The transaction logs show both program IDs clearly:

```
Program 52ygtCajxhTGpFVGS9qY4YmQ8JWovkcE4GhyYhUvY6KM invoke [1]    ← Quasar caller
Program 6st6jXFkwxCBqrwkaDBz17S1HwPgVXGFC7p3k5VNTMFa invoke [2]    ← Anchor vault
Program log: AnchorError ... Error Code: Unauthorized. Error Number: 6001.
Program 6st6jXFkwxCBqrwkaDBz17S1HwPgVXGFC7p3k5VNTMFa failed: custom program error: 0x1771
Program 52ygtCajxhTGpFVGS9qY4YmQ8JWovkcE4GhyYhUvY6KM failed: custom program error: 0x1771
```

Program IDs and custom error codes propagate through CPI chains and are visible in the logs. This means IDL-based error resolution (fetching the IDL for the failing program and mapping the error code to a human-readable message) is feasible from the logs even when the top-level `TransactionError` doesn't include the originating program.

## Framework Ecosystem Comparison

| Feature | Anchor | Quasar | Native Rust | Pinocchio |
|---------|--------|--------|-------------|-----------|
| `no_std` | No | **Yes** | Manual | Yes |
| Zero-copy accounts | Partial (`zero_copy`) | **Default** | Manual | Yes |
| Heap allocations | Yes | **No** | Depends | No |
| Proc macros | Yes | **Yes** | No | No |
| SPL Token support | Yes | **Yes** | Manual | Manual |
| IDL generation | Yes | **Yes** | No | No |
| CLI tooling | Yes | **Yes** | No | No |
| CPI helpers | Generated | **Generated + Raw** | Manual | Manual |
| Events | Yes | **Yes** | Manual | No |
| Error codes | Yes | **Yes** | Manual | Manual |
| CU Profiler | No | **Yes** | No | No |
| Learning curve | Low | **Low** (Anchor-like) | High | Medium |
| Maturity | Production | **Beta** | N/A | Growing |

## Links

- **Quasar repo**: https://github.com/blueshift-gg/quasar
- **QuasarSVM**: https://github.com/blueshift-gg/quasar-svm
- **Blueshift Labs**: https://blueshift.gg/labs
- **Blueshift Research**: https://blueshift.gg/research
- **Quasar Docs**: https://quasar-lang.com
- **Dean Little (X)**: https://x.com/deanmlittle
- **Blueshift (X)**: https://x.com/blueshift
- **Learn Blueshift**: https://learn.blueshift.gg


Decompile sbpf: 
```bash
llvm-objdump \
--demangle \
--print-imm-hex \
-g --full-leading-addr \
--debug-vars --section-headers \
--symbolize-operands \
--source --disassemble sbpfCounter.so > asm-counter-assembly.s
```

Decompile quasar: 
```bash
~/.cache/solana/v1.44/platform-tools/llvm/bin/llvm-objdump \
  --triple=sbf \
  --demangle \   
  --print-imm-hex \     
  --section-headers \           
  --disassemble \     
  quasar-counter/target/deploy/quasar_counter.so > quasar-counter-assembly.s
```

disassemlbe the anchor vault 
```bash 
~/.cache/solana/v1.44/platform-tools/llvm/bin/llvm-objdump \
  --triple=sbf \
  --demangle \
  --print-imm-hex \
  --section-headers \
  --disassemble \
  anchor-vault/target/deploy/anchor_vault.so > anchor-vault-assembly.s
```

