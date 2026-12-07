# SQL Injection Exploitation — WebGoat

**Tools:** OWASP WebGoat · Docker · Kali Linux
**Focus:** Injection attacks and their impact on confidentiality, integrity, and availability

## What I did

I explored SQL injection vulnerabilities in WebGoat, OWASP's intentionally insecure training application: finding vulnerable input fields, executing basic and advanced injection techniques, and measuring the impact of each attack against the CIA triad.

## Environment

WebGoat ran in a Docker container on a Kali Linux VM, accessed at `http://localhost:8080/WebGoat`:

```
docker run -d -p 8080:8080 -p 9090:9090 webgoat/webgoat
```

I also attempted to deploy DVWA for extra practice; its x86_64 Docker image was incompatible with the ARM-based Kali system, so all exercises were completed in WebGoat, which offered the fuller set of scenarios.

## Techniques practiced

**Basic**
- String-based injection — single quotes (`'`) to break query structure
- Authentication bypass — `' OR '1'='1`, `admin' --`
- Numeric injection — `1 OR 1=1` in numeric fields

**Advanced**
- UNION-based extraction — `UNION SELECT` to pull data from other tables
- Blind SQL injection — boolean-based inference from true/false responses
- Error-based injection — forcing database errors that leak information
- Query chaining — appending statements with semicolons (`;`)
- Time-based attacks — `SLEEP()` to infer data from response timing

## Impact demonstrated (CIA triad)

- **Confidentiality** — extracted sensitive data, including usernames and passwords
- **Integrity** — modified database records, including employee salaries
- **Availability** — deleted database tables, making data inaccessible

## Takeaway

SQL injection remains one of the most damaging web vulnerabilities because a single unvalidated input can compromise the entire database behind an application. Parameterized queries and prepared statements — not input filtering alone — are the reliable defense.

## References

- OWASP — WebGoat: https://github.com/WebGoat/WebGoat
- OWASP — SQL Injection Prevention Cheat Sheet: https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html
- PortSwigger — SQL injection cheat sheet: https://portswigger.net/web-security/sql-injection/cheat-sheet


**Full document as PDF:** [document.pdf](document.pdf)
