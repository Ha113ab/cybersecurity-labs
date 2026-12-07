# OSINT Reconnaissance — Passive Target Profiling

**Tools:** Recon-ng · Sublist3r · Certificate Transparency logs (crt.sh) · Base64 decoding
**Focus:** The reconnaissance phase of a security assessment — what an attacker can learn without ever touching the target

## What I did

I ran a passive reconnaissance exercise against a target organization's public footprint: enumerating subdomains, mining certificate transparency logs, and manually verifying what the discovered assets disclosed — all without triggering a single alert on the target side.

## Method and findings

**Automated enumeration**
- Started with the Recon-ng framework; when its `hackertarget` module configuration hit syntax issues with the SOURCE parameter, I troubleshot, adapted, and pivoted tools instead of stalling.
- Sublist3r enumerated **8 subdomains**, including high-value entry points such as the mail portal and the cloud offering.

**Certificate transparency**
- Applied CT-log analysis (via crt.sh) to surface subdomains that DNS-based tools miss — including infrastructure the organization may not realize is publicly documented.

**Manual verification**
- Browsed the discovered assets and catalogued what they exposed: the webmail portal, an IT support contact, the leadership team, a sales contact's email address, and the product catalogue.
- Decoded a Base64-encoded string hidden on one page, which resolved to a concealed URL.
- Read the page source and found the target's own hints referencing standard OSINT tooling — confirmation the techniques used are the standard playbook, not exotic ones.

## Takeaway

Reconnaissance is an iterative cycle — automated enumeration, manual verification, decoding obfuscated clues — not a single tool run. The exercise made the defensive point concretely: a large share of an organization's sensitive information is already public, which is why recon is a prerequisite for both offensive testing and proactive defense.

## References

- Kali Linux documentation: https://www.kali.org/docs/
- Sublist3r: https://github.com/aboul3la/Sublist3r
- Certificate Transparency search: https://crt.sh


**Full document as PDF:** [document.pdf](document.pdf)
