# Bypassing Authorization in OWASP Juice Shop (IDOR)

**Tools:** Burp Suite · Docker · Kali Linux · Firefox
**Focus:** Broken access control — Insecure Direct Object Reference (IDOR)

## What I did

I bypassed the authorization controls of the OWASP Juice Shop web application by intercepting and manipulating HTTP requests with Burp Suite. The application authenticated users with JWT tokens but never verified whether a user was actually allowed to access the resource they requested — so changing one parameter was enough to read another user's data.

## Method

1. **Environment setup** — Ran Juice Shop in Docker (`docker run -d -p 3000:3000 bkimminich/juice-shop`) on Kali Linux and registered a test account.
2. **Proxy configuration** — Configured Burp Suite as an intercepting proxy (listener on port 8080, Firefox routed through it, intercept enabled).
3. **Traffic capture** — Added items to my cart and viewed it, generating a `GET /rest/basket/6` request containing my Basket ID and authorization token.
4. **Exploitation** — Modified the Basket ID from `6` to `1` in the intercepted request and forwarded it. The server returned another user's shopping cart — no authorization check stood in the way. The bypass worked on the first attempt; the full process from setup to exploitation took about 15 minutes.

## Challenges

- Burp Suite initially did not intercept localhost traffic; I resolved this by browsing to the Kali machine's IP address instead of `localhost`.
- With intercept on, every request pauses until manually forwarded — slower navigation, but precise control over request manipulation.

## Takeaway

Authentication is not authorization. Predictable, sequential object IDs with no per-resource permission check turn a minor design shortcut into a direct data-exposure vulnerability. Every resource access has to verify that the requesting user owns — or is permitted to see — that specific resource.

## References

- OWASP Foundation — OWASP Juice Shop: https://github.com/juice-shop/juice-shop
- PortSwigger — Burp Suite documentation: https://portswigger.net/burp/documentation


**Full document as PDF:** [document.pdf](document.pdf)
