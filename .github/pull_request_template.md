## Summary

<!-- Кратко опишите, что изменено и зачем. -->

## Surfaces Touched

- [ ] `crates/poster-core`
- [ ] `crates/poster-cli`
- [ ] `src-tauri`
- [ ] `ui`
- [ ] CI / packaging / docs

## Verification

- [ ] Frontend checks passed (`npm --prefix ui run typecheck`, `npm --prefix ui run build`)
- [ ] Rust checks passed (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`)
