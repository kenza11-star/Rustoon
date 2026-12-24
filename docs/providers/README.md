# Sources

One file per provider compiled into the app, plus the sources that are only
linked. A test in `crates/core` fails when a built-in provider has no file here
with its provenance, permission, features and test evidence. The rules are in
[provider-policy.md](../provider-policy.md).

A source counts as integrated only when its catalog, title details, chapter list
and pages in the reader have all been checked. A website that opens proves
nothing.
