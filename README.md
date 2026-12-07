# Cybersecurity Labs — Security Testing Portfolio

**Haileab T. Bekele**

Hands-on security labs I designed, executed, and documented in my own lab environment: web application exploitation, vulnerability scanning, OSINT reconnaissance, and password-cracking tooling — including a multithreaded password cracker I wrote from scratch in Rust.

All work was performed in isolated lab environments against intentionally vulnerable applications (OWASP Juice Shop, WebGoat, DVWA) and public test targets built for security practice (testphp.vulnweb.com). Nothing here was run against systems I do not own or have permission to test.

## Projects

| # | Project | Focus | Key tools |
|---|---------|-------|-----------|
| 01 | [IDOR Authorization Bypass — OWASP Juice Shop](01-owasp-juice-shop-idor/) | Broken access control / IDOR exploitation | Burp Suite, Docker, Kali Linux |
| 02 | [SQL Injection — WebGoat](02-sql-injection-webgoat/) | Injection attacks: basic, UNION, blind, error-based, time-based | WebGoat, Docker, Kali Linux |
| 03 | [Path Traversal — DVWA](03-path-traversal-dvwa/) | Directory traversal, sensitive file disclosure | DVWA, Apache, MySQL |
| 04 | [Web Vulnerability Scanning — Nikto](04-nikto-web-vulnerability-scanning/) | Vulnerability scanning, findings analysis, report export | Nikto, Kali Linux |
| 05 | [OSINT Reconnaissance](05-osint-reconnaissance/) | Passive recon: subdomain enumeration, certificate transparency | Recon-ng, Sublist3r, crt.sh |
| 06 | [Rust Password Cracker](06-rust-password-cracker/) | Multithreaded SHA-256 dictionary attack — original code | Rust, Cargo, rockyou.txt |
| 07 | [Rainbow Table Password Cracking](07-rainbow-table-password-cracking/) | Hash generation and rainbow table attacks | Kali Linux, MD5, rainbow tables |
| 08 | [PDF Password Cracking — John the Ripper](08-pdf-password-cracking/) | Encrypted-file password recovery | John the Ripper, Kali Linux |

## Lab environment

- Kali Linux virtual machines (UTM / VirtualBox), Docker containers for vulnerable applications
- All targets local or explicitly public practice targets

## Skills demonstrated

Web application security testing (OWASP Top 10) · Burp Suite request interception and manipulation · SQL injection techniques and impact analysis · Vulnerability scanning and findings triage · OSINT and reconnaissance methodology · Password security: dictionary attacks, rainbow tables, hashing weaknesses · Rust systems programming (threading, shared state, file I/O) · Technical documentation of methodology, results, and remediation
