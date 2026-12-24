---
name: sigmaos-debian-mint-parity
description: Debian trixie and Linux Mint parity rules for SigmaOS-ssh-port-forward-plugin (system, Rust).
---

# SigmaOS-ssh-port-forward-plugin — Debian & Linux Mint Parity Skill

Apply this skill when aligning `SigmaOS-ssh-port-forward-plugin` (`Security, Sandboxing & Identity`) with Debian `trixie` and Linux Mint (`LMDE`/`Wilma`) engineering quality while preserving strict SigmaOS identity.

## 1. Domain Parity Benchmarks (Internal Reference Only)

- **Debian Benchmark:** Debian Hardening (`-fPIE`, `_FORTIFY_SOURCE=3`, AppArmor/Landlock) and Tails/Parrot ephemeral `/run` live hardening
- **Linux Mint Benchmark:** Fedora SELinux enforcing, Kali forensic/audit isolation (`kali-tweaks`, non-root capture), Qubes `qrexec`, and Mint `ufw` defaults
- **Contract:** `provides`: none · `depends_on`: none

## 2. Packaging, FHS & Identity Rules

- Enforce `0700`/`0600` secret file modes, zero hardcoded credentials, opt-in debug modes, and fail-closed auth.
- Follow Debian Policy / `usrmerge` FHS paths (`/usr/bin`, `/usr/lib`, `/etc/sigmaos`) and support `SOURCE_DATE_EPOCH` for reproducible builds.
- Use `deb822` `.sources` with `signed-by=` keyrings (never `apt-key`) and pin `trixie` (never floating `stable`).
- **SigmaOS Identity Only:** Never emit external distro or upstream project names in shipped code, CLI `--help`/`--version`, UI, `README.md`, `STATUS.md`, or `wiki/Home.md`.
- Keep `COMPONENT.toml` and `tools-sigmaos.sh` synchronized with `SigmaOS/COMPONENTS.toml`.
