# Keryx Inbox

A native Rust notification service for a single graphical login. No disk database, outbound network connection, sound player, shell commands, or notification actions. Keeps the newest 64 messages in session memory; logout or restarting the daemon clears everything. This daemon **does not draw windows**: the desktop panel reads the API below. Only one desktop notification service may own the standard name at a time.

## Build and try

Use the Cargo lockfile: `cargo test --locked && cargo build --release --locked`. On a system with a session bus and GLib tools, run `tests/session-smoke.sh target/release/keryx-notify`; it creates a disposable bus with synthetic messages. Start the binary **inside the graphical user session**, never as root. A second service will not replace the current owner.

## API

Bus name `org.freedesktop.Notifications`, session bus only. Standard [notification methods](https://specifications.freedesktop.org/notification/latest/protocol.html) on `/org/freedesktop/Notifications`. Advertises only plain-text bodies. Incoming path/URL/icon/action hints never launch or open anything. Sender names are claims, not identities. The transient hint excludes sensitive one-shot messages from history. Expiry closes the live alert, not its non-transient history entry. An explicit CloseNotification withdraws an active item from history as well.

At `/org/keryxlinux/Notifications`, interface `org.keryxlinux.Notifications`:

| Method/signal | Contract |
|---|---|
| GetRecent() | Array of (uint32 ID, app, summary, body), newest first; excludes transient messages. |
| GetActive(id) | Same array shape, with zero or one item including transient; for currently active alerts. |
| GetDnd(), SetDnd(bool) | When enabled, leave history updating but suppress new Alert signals. |
| ClearHistory() | Erase the inbox and dismiss live alerts, only on an explicit user action from the UI. |
| Changed() | Refresh history and DND state. |
| Alert(id) | Eligible for a popup; the frontend should read GetActive(id). |

The UI must render the returned strings as **plain text**, never markup, commands or links. Lengths are limited to 96, 192 and 1,024 Unicode scalar values; control characters and bidi-direction overrides are removed. Session processes share the bus: the inbox is **not** a confidentiality boundary between apps under the same account. There is no persistent DND setting across logout in this release. Alerts are never forwarded to an agent or external account.
