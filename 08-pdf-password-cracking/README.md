# Cracking a Password-Protected PDF — John the Ripper

**Tools:** John the Ripper · Kali Linux
**Focus:** Encrypted-file password recovery, offline dictionary attacks

## What I did

I recovered the password of a protected PDF file using John the Ripper: extracting the file's password hash and running an offline dictionary attack against it until the password was recovered and the document opened.

## Method

1. **Tool selection** — Chose John the Ripper as the primary tool over a basic homegrown cracker: it is the industry-standard password recovery tool, with mature format support and attack modes.
2. **Hash extraction** — Pulled the PDF's encryption hash into a John-compatible format.
3. **Dictionary attack** — Ran John against the extracted hash with a wordlist; because the attack is offline, the file itself never rate-limits or locks — the only cost is compute time.
4. **Verification** — Used the recovered password to open the protected PDF and confirm full access to its contents.

## Takeaway

A PDF password is only as strong as the password itself. Offline attacks face no lockouts, so a short or common password falls in minutes regardless of the encryption around it — document protection needs long, unique passphrases, and sensitive files need real access control, not just a password prompt.

## References

- John the Ripper: https://www.openwall.com/john/
- Kali Linux documentation: https://www.kali.org/docs/


**Full document as PDF:** [document.pdf](document.pdf)
