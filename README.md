# fjell-registry · Rust

Register scoped readers and resolve the correct one from the ordered kinds in an Item key. Handle missing and duplicate registrations explicitly.

[Source preview 0.1.0-alpha.1](https://github.com/fjellgrunn/rust-registry/tree/a64de8951554f4fc14690a2f9b87557ae84cc225) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Select a reader

Register a reader using the complete sequence of key types. Resolve an entry under the declared parent kinds and reject an unregistered path. Check access to a referenced record separately, even if both readers use the same database.

**Public API** · `Registry`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-registry = { git = "https://github.com/fjellgrunn/rust-registry", rev = "a64de8951554f4fc14690a2f9b87557ae84cc225" }
```

[API reference](https://getfjell.com/registry.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-registry) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-registry)

## Implementation details

Register the leaf kind followed by the immediate parent and then the remaining
ancestors. A primary key uses a one-element coordinate. Registration refuses duplicate
coordinates. Every successful lookup must return an Item with the original key.
Use a separate registry for each authorization context or inject an already scoped reader.

## Try this checkout

```sh
cargo test --locked --all-features
```

Create `Registry::default()`. Use `registry.register(&["entry", "statement", "account"], reader)?`
and call `registry.get(&key)?` with the `Reader` trait in scope.

## Component boundary

- Cargo crate `fjell-registry` exposes `fjell_registry`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related libraries · [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core) · [validation](https://github.com/fjellgrunn/rust-validation)
- The [component guide](https://getfjell.com/registry.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-registry)
