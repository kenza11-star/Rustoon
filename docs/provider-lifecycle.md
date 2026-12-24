# Provider lifecycle

Providers are compiled into the app. Adding, changing or removing one ships as
an app update; no code or rules are downloaded at run time. What a provider may
be is in [provider-policy.md](provider-policy.md).

| State | What happens | Tested in |
| --- | --- | --- |
| Registered | The manifest is validated; duplicates are refused | `provider_manager` |
| Built for another provider API | Not loaded; listed with the reason | `core` |
| Health checked | The source is asked directly; the last outcome is shown until the app closes | `provider_manager`, `core` |
| Enabled (default) | Calls run with a deadline; a panic or bad data affects only that call | `provider_manager` |
| Unreachable | Stored details, chapters, page lists and cached pages still work | `core` |
| Switched off by the user | No requests are made; stored data stays readable | `core` |
| Updated (manifest `version` differs) | Its stored page lists are dropped and fetched again; downloaded chapters are kept | `core` |
| Removed from the app | Library and history remain; downloaded chapters stay readable; nothing new is fetched | `core` |

A provider author bumps `version` whenever page addresses or identifiers change
meaning. Content and chapter identifiers must stay stable across versions;
there is no identifier migration. Going back to an older version counts as a
change too.

Updating providers without an app release is deliberately not offered. See
[the sandbox experiment](../experiments/wasm-provider-lab/README.md) for what
it would take.
