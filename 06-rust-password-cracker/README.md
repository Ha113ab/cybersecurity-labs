# Multithreaded Password Cracker — Rust

**Language:** Rust · **Crates:** `sha2`, `num_cpus`
**Focus:** Dictionary attacks against SHA-256 hashes, parallel processing, password security

## What I built

A password cracker written from scratch in Rust. Given a target SHA-256 hash, it loads the rockyou wordlist (14 million common passwords), splits it into chunks across every available CPU core, and hashes each candidate in parallel until it finds the match — reporting the password, its position in the wordlist, and the elapsed time.

## How it works

```
Wordlist (rockyou.txt) ──► split into per-core chunks
                              ├─ Thread 1 → hash & compare ─┐
                              ├─ Thread 2 → hash & compare ─┤
                              ├─ Thread 3 → hash & compare ─┼─► first match wins,
                              └─ Thread 4 → hash & compare ─┘   all threads stop
```

- **Shared state** — the target hash and wordlist are shared across threads with `Arc`; the result slot is an `Arc<Mutex<Option<…>>>`.
- **Early exit** — every thread checks the shared result before each candidate, so the search stops the moment any thread finds the password.
- **Input validation** — the target must be a 64-character hex string (a SHA-256 digest) before any work starts.

## Run it

```
cargo run -- <sha256-hash>
```

(Requires `rockyou.txt` in the working directory.)

Source: [`src/main.rs`](src/main.rs) · [`Cargo.toml`](Cargo.toml)

## Challenges

The build environment fought back before the code did — a corrupted Rust toolchain installation had to be removed and reinstalled before the project would compile, a reminder that tooling fluency includes recovering your own environment.

## Ethics

Password-cracking tools are dual-use, and I treated this project that way. Legitimately, they are essential for security auditing (testing whether an organization's passwords withstand attack before a real attacker tests them) and for digital forensics under legal authority. The same code in the wrong hands means account takeover, identity theft, and fraud. My rule is simple: this tool runs only against systems I own or have explicit permission to test. Technical capability is not a justification — and the defensive lesson of the project is why strong password policies, multi-factor authentication, and salted, slow hashing matter.

## References

- Rust programming language: https://www.rust-lang.org
- `sha2` crate: https://docs.rs/sha2


**Full document as PDF:** [document.pdf](document.pdf)
**Lab report as PDF:** [lab-report.pdf](lab-report.pdf)
