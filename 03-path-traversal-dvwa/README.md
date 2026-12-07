# Path (Directory) Traversal Exploitation — DVWA

**Tools:** DVWA (Damn Vulnerable Web Application) · Kali Linux · Apache2 · MySQL · Firefox
**Focus:** Directory traversal, sensitive file disclosure, input validation failures

## What I did

I exploited a path traversal vulnerability in DVWA to read files on the server outside the web root — including the system password file — by manipulating the file path parameter the application passed to the filesystem without validation.

## Environment

DVWA was installed on a Kali Linux VM with Apache2 and MySQL. After configuring the database, I set the DVWA security level to **Low** to test the basic form of the vulnerability and accessed the application locally through Firefox.

## Method

1. Identified the file-inclusion functionality that takes a user-supplied path parameter.
2. Substituted traversal sequences (`../`) for the legitimate file path to walk up the directory tree.
3. Retrieved `/etc/passwd` from the server — proof that the application would serve arbitrary files it had no business exposing.
4. Completed a basic file-transfer step to move retrieved content off the target for analysis.

## Impact

In a real deployment, the same flaw exposes configuration files, source code, logs, and credential stores — a direct confidentiality breach that can escalate into full system compromise. The distance from "found the parameter" to "reading system files" was a handful of requests.

## Takeaway

A simple omission — failing to validate and sanitize file path input — creates a serious security risk. User-supplied paths must be canonicalized, checked against an allowlist of intended files, and confined to the directory the application means to serve.

## References

- OWASP — Path Traversal: https://owasp.org/www-community/attacks/Path_Traversal
- PortSwigger — Directory traversal: https://portswigger.net/web-security/file-path-traversal
- DVWA: https://github.com/digininja/DVWA


**Full document as PDF:** [document.pdf](document.pdf)
