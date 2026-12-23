# Fjell registry for Rust

**Source preview · Rust 1.89+ · Apache-2.0**

Route each Fjell key to a reader registered for its entire type path.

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
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core) · [validation](https://github.com/fjellgrunn/rust-validation)
- The [component guide](https://getfjell.com/registry.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-registry)
