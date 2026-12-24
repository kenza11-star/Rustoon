# Provider policy

A source is only integrated when its permission to be read by an app is
documented. No scraping of sites that prohibit it, no DRM, paywall, login or
rate limit workarounds, and no identity rotation.

| Provider | Permission | Access | Notes |
| --- | --- | --- | --- |
| `demo` | CC0-1.0, written for this app | none, pages are drawn on device | fixtures |
| `commons` | Public domain, checked per file | [MediaWiki API](https://www.mediawiki.org/wiki/API:Imageinfo) | fixed list of works |
| `peppercarrot` | [CC BY 4.0](https://www.peppercarrot.com/en/license/index.html) | [documented public API](https://www.peppercarrot.com/en/documentation/130_API.html) | attribution shown with every title |

Evidence for each is in [providers/](providers/). Sources without permission are
[links only](providers/linked-sources.md).

## Rules enforced in code

- Manifests without a permission statement and attribution are refused.
- A provider's requests, redirects and images are limited to its listed hosts.
- HTTPS only; bounded retries; long `Retry-After` values are not overridden.
- Every operation has a deadline and a panic barrier.
- Results naming another provider or host are rejected.
- Providers can be disabled one by one; stored library data stays.

## Attribution

Pepper&Carrot is by David Revoy, <https://www.peppercarrot.com>, licensed under
CC BY 4.0. Rustoon shows the pages unchanged.
