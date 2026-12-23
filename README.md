# SigmaOS Notifications

Unified notification daemon for SigmaOS with libnotify compatibility.

## Overview

SigmaOS Notifications provides a unified notification system for SigmaOS, compatible with libnotify for integration with existing applications.

## Features

- Unified notification daemon
- libnotify compatibility
- SigmaOS theming
- Notification history
- Urgency levels

## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-notifications) - Full Wiki documentation for all SigmaOS components

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-notifications)
- [SigmaOS project](https://github.com/AaryanSinghChauhan09/Sigma)
- [SigmaOS ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO)


## Commands

```sh
usage: sigmaos-notify <command> [args]
commands:
  notify <app> <summary> [body] [priority]   post a notification
  dismiss <id>                              dismiss by id
  dismiss-app <app>                         dismiss all from an app
  list                                      list active notifications
  history                                   show dismissed history
  expire <min-seq>                          expire notifications below seq
  status                                    counts + state path
priorities: low, normal, high, critical
```

Run `sigmaos-notify --help` (or with no arguments) for usage.

## What's next

- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **System Services** repositories:

- [SigmaOS-pkg-core](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-core) — Package format core — name/version validation, dependency parsing, version-constraint matching
- [SigmaOS-skills](https://github.com/AaryanSinghChauhan09/SigmaOS-skills) — Skills component for SigmaOS
- [SigmaOS-wiki-hub](https://github.com/AaryanSinghChauhan09/SigmaOS-wiki-hub) — Fleet wiki aggregator — page index build, search, browse by category, table of contents