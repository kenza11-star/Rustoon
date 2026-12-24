# Sandboxed provider experiment

Could providers be shipped separately from the app and run as untrusted
WebAssembly? `cargo test` here shows the isolation half works with `wasmi`: no
imports, bounded fuel, memory and output, validated data.

Not solved, and why no app uses this:

- A real provider must fetch pages. That needs a host `fetch` function that
  enforces the network policy (allow-listed hosts, HTTPS, size and rate
  limits). It is the security-critical part and is not written.
- Updates would need signed packages, key rotation and revocation.
- App store rules restrict downloading executable code, on iOS especially.
  Check the current rules before shipping anything like this.
- The interface here has one call and no version negotiation.
