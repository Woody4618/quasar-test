#!/bin/bash
set -e
echo "=== Installing solana-verify from master ==="
cargo install --git https://github.com/solana-foundation/solana-verifiable-build solana-verify 2>&1
echo "=== Done. Version: ==="
solana-verify --version
