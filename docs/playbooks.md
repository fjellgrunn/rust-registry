# Fjell registry for Rust playbooks

## Change the component

1. Register one entry reader for (entry, statement, account) and a second for (entry, report).
2. Supply local zero to each. Verify the path selects the correct reader exactly once.
3. Try an unknown coordinate and a duplicate registration. Both must fail without replacing the existing reader.
4. Return an Item owned by a different account. Reject it even when its leaf ID and type match.

## Verify in isolation

Use a clean checkout with Rust 1.89+ and Git. The following commands exercise this package.

```sh
cargo test --locked --all-features
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```

## Check downstream compatibility

Pin the new commit in a disposable checkout of the [Rust integration repository](https://github.com/fjellgrunn/rust).
Update each intervening dependent in order so all callers use one copy of each typed contract.
Re-run the account and storage exercises and compare the output with the
[shared fixture](https://github.com/fjellgrunn/graph-api/blob/main/fixtures/items.json).
Read the [cross-language playbook](https://getfjell.com/agents.html#exchange) before
changing identity, wire data or ordering. Preserve the last known working references
until downstream verification finishes. Restore those references if it fails.
