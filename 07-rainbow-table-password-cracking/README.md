# Rainbow Table Password Cracking — Linux

**Tools:** Kali Linux · MD5 · Rainbow table generation and cracking tools
**Focus:** Precomputation attacks — trading storage and preparation time for near-instant hash reversal

## What I did

I generated password hashes and then attacked them with rainbow tables: precomputed chains of hashes and passwords that reverse a hash by lookup instead of brute force.

## Method

1. **Hash generation** — Produced an MD5 hash of the numeric password `1234`:
   ```
   echo -n "1234" | md5sum
   → 81dc9bdb52d04dc20036dbd8313ed055
   ```
2. **Table parameters** — Configured a rainbow table for the MD5 numeric space: 4-character minimum and maximum length, chain length 10,000, 10,000 chains (`md5 numeric 4 4 0 10000 10000 0`).
3. **Table generation and attack** — Built the tables, then used them to recover plaintext passwords from their hashes — demonstrating how a one-time precomputation cost turns every later crack of the same space into a lookup.

## Takeaway

Rainbow tables are exactly why unsalted, fast hashes (MD5, SHA-1, raw SHA-256) are unsafe for password storage: anyone can precompute the space once and reuse it forever. Salting defeats precomputation, and slow, memory-hard hashing functions (bcrypt, scrypt, Argon2) make each guess expensive — the two controls this attack makes necessary rather than theoretical.

## References

- Kali Linux documentation: https://www.kali.org/docs/
- Project RainbowCrack: http://project-rainbowcrack.com


**Full document as PDF:** [document.pdf](document.pdf)
