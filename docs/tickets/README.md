# Settings lock: tickets

Goal: only Windows admins can change edgeblend settings, because small changes can easily break the
calibration. Status: **planned, not started**.

This guards against accidental or casual changes. It does not stop a determined user: the app is
installed per user and accepts another config path at launch.

| Ticket | Title | Depends on |
|---|---|---|
| [LOCK-1](LOCK-1-shared-config.md) | Move settings to a shared, admin-writable location | - |
| [LOCK-2](LOCK-2-locked-mode.md) | Locked mode in the app | LOCK-1 |
| [LOCK-3](LOCK-3-admin-unlock.md) | Admin unlock | LOCK-2 |
| [LOCK-4](LOCK-4-setup-script.md) | One-time setup script | LOCK-1 |
