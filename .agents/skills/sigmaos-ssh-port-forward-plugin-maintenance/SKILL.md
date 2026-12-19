---
name: sigmaos-ssh-port-forward-plugin-maintenance
description: "Maintain SigmaOS-ssh-port-forward-plugin (system): SSH port-forward manager plugin"
---

# SigmaOS-ssh-port-forward-plugin Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-ssh-port-forward-plugin` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-ssh-port-forward-plugin` · **Version:** `0.1.0` · **Category:** `system` · **Maturity:** `Unspecified`
- **Primary Language:** `Rust` · **Source Files:** 1 (292 non-empty LOC) · **Dedicated Test Files:** 0
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Missing — enforce in crate root
- **Provides:** None declared
- **Depends On:** None declared
- **Test Evidence:** See STATUS.md and local cargo/shell checks
- **Next Milestone:** Maintain test parity and close open competitor gaps

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/lib.rs`

## 3. Domain Rules & Open-Source OS Parity (Security, Sandboxing & Identity)

- **Competitor Parity Benchmarks (Internal Reference Only):** Linux Landlock/seccomp, AppArmor/SELinux, OpenBSD pledge/unveil, FreeBSD Capsicum, KeePassXC/PAM.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Zero hardcoded secrets, tokens, or default passwords; use environment variables or `SigmaOS-secret-manager`.
  - Enforce `0700` config directories and `0600` secret/state files on Unix; reject symlinks on sensitive reads/writes.
  - Fail closed on authentication, permission, TLS/crypto, or policy parsing errors.
  - Sanitize all untrusted inputs and redact secrets from logs and error messages.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Add deterministic negative tests for unauthorized access, malformed tokens, and symlink rejection.
- [ ] Audit dependencies and GitHub Actions for supply-chain pinning.
- [ ] Document threat model and security defaults in `wiki/`.
- [ ] Add `#![forbid(unsafe_code)]` to crate root (`src/lib.rs` / `src/main.rs`).
- [ ] Add `tests/` integration tests using Arrange-Act-Assert (AAA) and FIRST principles.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
