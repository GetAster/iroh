# Aster patch ledger: iroh

This repository is Aster's fork of [n0-computer/iroh](https://github.com/n0-computer/iroh). Aster carries the patches listed below on top of upstream releases. Upstream maintainers are welcome to incorporate any of them, in whole or in part, at their discretion.

The fork manifest for the whole Aster iroh stack (noq, iroh, iroh-blobs, iroh-docs, iroh-gossip, iroh-util, plus the Salvo record) is `iroh-fork-manifest.toml` in the Aster repository (the only copy). This repository used to hold a canonical copy, `docs/aster-fork-manifest.toml`; that copy is retired and is no longer updated (see "Porting to a new upstream release").

## Branch and tag model

- `main` is upstream `main` plus one commit: the Aster README preamble and this ledger. Nothing is built from `main`. It is refreshed with `git merge upstream/main` and is never reset or force-pushed. Ledger edits are commits on `main`, never on `upgrade/*`.
- `upgrade/<repo>-v<upstream version>` (for example `upgrade/iroh-v1.4.0`, `upgrade/iroh-blobs-v0.103.1`) is the patched integration line: the upstream release plus the patches in this ledger. A new upstream base always gets a new branch, cut from the upstream release tag; Aster-only fixes and re-pins append to the current branch. Per-minor names (`upgrade/iroh-blobs-v0.103`, `upgrade/salvo-v1.0`, …) are historical. Consumers pin commits on it. Published `upgrade/*` branches and tags are never rewritten; a failed attempt is superseded by new commits and a new version.
- Topic branches carry one change each, are named for the change (for example `feat/read-into`, `security/plumtree-bounds`), are based on the upstream release tag (or, for a patch that builds on another patch, on that prerequisite's commit, recorded in its row), and are cherry-picked with `git cherry-pick -x` onto the upgrade branch, so every upgrade-branch commit names its source.
- Version (option E, from 2026-10-25): a release with Aster patches publishes as `major.minor.P` with `P = 1000 * (upstream_patch + 1) + n`, where `n` (1 to 999) counts Aster patch releases on that upstream version (upstream 1.4.1 plus the first is `1.4.2001`), so it never collides with a crates.io release. Canonical rule: `_internal/docs/aster-rpc/261003_fork-pin-upgrade-runbook.md`; `publish-native-stack.py check` enforces it. Already-published versions (1.4.0 and earlier) are grandfathered. A re-pin without a code change keeps the version and takes the tag suffix `-p<n>`.
- Tags: `aster-<repo>-v<published version>` (re-pins `aster-<repo>-v<published version>-p<n>`), created only after the Aster consumer trial passes against those exact commits, because tags cannot be moved.
- The fork manifest is `iroh-fork-manifest.toml` in the Aster repository (the only copy).
- Aster does not submit patches upstream; upstream maintainers are welcome to take any patch here.

Historical and current tag schemes in this repository:

- `aster-iroh-v<version>`, for example `aster-iroh-v1.0.0-rc.0`, `aster-iroh-v1.0.1`, `aster-iroh-v1.3.2`, `aster-iroh-v1.4.0`.
- `aster-iroh-v<version>-p<n>`, a later commit at the same crate version: docs-only retags (`aster-iroh-v1.0.0-rc.1-p1`, `-rc.1-p2`, `aster-iroh-v1.0.0-p1`; historical: docs no longer live on `upgrade/*`, so there are no more docs-only retags) or pin-only changes (`aster-iroh-v1.0.1-p1`, `aster-iroh-v1.3.0-p1`, `aster-iroh-v1.4.0-p1`, `aster-iroh-v1.4.0-p2`, `aster-iroh-v1.5.1003-p1`, `aster-iroh-v1.7.1001-p1`, `aster-iroh-v1.7.1001-p2`).

## Current release

| Field | Value |
|---|---|
| Upstream base | `v1.7.0` (`21eba9a79aacee3542db5ca2e820c8414e36f26f`) |
| Integration branch | `upgrade/iroh-v1.7.0` |
| Tag | `aster-iroh-v1.7.1002-p1` (previous pin `aster-iroh-v1.7.1002`) |
| Pinned commit | `1f965b7fefca4ae03bc07182653d50599cfc3b39` |
| Crate version | 1.7.1002 |
| Crates pinned from this fork | `iroh`, `iroh-base`, `iroh-relay` |
| Crates published to the Aster registry | `iroh`, `iroh-base`, `iroh-dns`, `iroh-relay` |
| Source repository | `https://forge.emrul.dev/Aster/iroh.git` |

This fork depends on Noq 1.7.1004 (`cc9635298`, tag `aster-noq-v1.7.1004`) through row 3. Iroh 1.7 needs netwatch 0.20.3 and n0-watcher 1.0.1, like 1.6, so the bridges do not move.

Registry bridges (unmodified crates.io source republished to the Aster registry with only dependency metadata rewritten, so an alternate-registry build never pulls a second copy of iroh):

| Bridge | Source | Commit | Version | Rewrites |
|---|---|---|---|---|
| `iroh-mdns-address-lookup` | `https://github.com/n0-computer/iroh-address-lookups` | `87fdd7ea1a902845695f8f685c1905f096b3d02d` | 0.4.0 | `iroh`, `iroh-base` |
| `iroh-tickets` | `https://github.com/n0-computer/iroh-tickets` | `4899684e1209dea29ed28aa2314450927557b037` | 1.0.0 | `iroh-base` |

Transitive crates.io constraints forced by upstream's dependency updates (not forks): `iroh-tickets = "=1.0.0"`; `iroh-mdns-address-lookup = "0.4"` (0.4.0 tracks iroh ^1.0.0; 0.3 pinned rc.1); `ed25519-dalek = "3.0.0"` (iroh 1.3.0 and 1.4.0 require `>=3.0.0-rc.0,<4.0.0`; the lock resolves 3.0.0); `netwatch` and `portmapper` 0.20.2 (net-tools `334793cfdaf3487db0c721b9312179a8ae3b0dcb`; iroh 1.5.0 requires `0.20.2`, which `^0.19.3` does not admit; netwatch 0.20.2 depends on `netdev = "0.47.0"`, which Aster pins through the `Aster/netdev` fork, `aster-netdev-v0.47.1001`). `irpc` 1.0.0 (an Aster bridge, see the noq ledger) names `iroh` as an optional dependency and is rewritten to the iroh fork. `n0-dns-resolver` 0.1.0 replaces hickory as a transitive dependency of `iroh-dns`; its normal dependencies include no noq or iroh crate (only a dev-dependency on `iroh-base`), so it needs no registry bridge.

Bootstrap pin block for source-tree builds (consumers install a versioned Aster SDK release instead and must not copy this):

```toml
[patch.crates-io]
iroh       = { git = "https://forge.emrul.dev/Aster/iroh.git", rev = "1f965b7fefca4ae03bc07182653d50599cfc3b39" }
iroh-base  = { git = "https://forge.emrul.dev/Aster/iroh.git", rev = "1f965b7fefca4ae03bc07182653d50599cfc3b39" }
iroh-relay = { git = "https://forge.emrul.dev/Aster/iroh.git", rev = "1f965b7fefca4ae03bc07182653d50599cfc3b39" }
```

The workspace version spec is `iroh = "=1.7.1002"`; the exact-pin version must track the fork's crate version.

### `upgrade/iroh-v1.7.0` stack

The 1.6 patches replayed on upstream v1.7.0, except `7b64c812d7` (row 33's X25519-only stopgap, which row 35 had already replaced) and `f6046a43e7` (the 1.6 port's provider-wiring fixup, folded into row 33's commit). Rows 33, 35 and 36 were re-cut on 1.7.0 (topics `defaults-aws-lc-v1.7.0` and `feat/pq-key-exchange-v1.7.0`), because upstream 1.7.0 now prefers the post-quantum hybrid itself (see their rows).

| Commit | Subject |
|---|---|
| `b48fc58a87` | feat(iroh): re-export noq::poll_driver for FFI consumers |
| `c4d04c605a` | chore: add docs/aster/ to gitignore for internal review docs |
| `638b25557f` | fix(socket): throttle transport recv-error logging to prevent log flood |
| `efff99857a` | chore: run cargo fmt after iroh 1.0.1 patch port |
| `a646d6e841` | fix(socket): reach a remote that restarted elsewhere while an old connection is open |
| `04166632e6` | fix(socket): derive the stateless reset key from the endpoint's secret key |
| `4769d52d45` | fix(net_report): an IPv6 path that drops UDP no longer holds the first report |
| `8ff6e39ffd` | fix(iroh): select paths by minimum RTT |
| `b8a47b6eca` | fix(iroh): match the selected path by remote address on every connection |
| `a33ec21ae9` | feat: default to aws-lc-rs instead of ring |
| `a91507792e` | feat(tls): pq-only and pq-preferred rustls providers |
| `d6b06aea77` | feat(iroh): pq-only peers and an infrastructure crypto provider |
| `24b14364e6` | test(iroh): key exchange policy of peers and infrastructure |
| `a07353c118` | chore: release iroh 1.7.1001 on noq 1.7.1001 |
| `74f41d088a` | chore: re-pin on noq 1.7.1002 |
| `e0ee9db02f` | chore: re-pin on noq 1.7.1003 |
| `ad37161422` | feat(iroh): log where refused connections come from, a bounded number of times |
| `c4173831ce` | chore: release iroh 1.7.1002 |
| `1f965b7fef` | chore: re-pin on noq 1.7.1004 |

### `upgrade/iroh-v1.6.0` stack (previous line)

| Commit | Subject |
|---|---|
| `d62c4260d5` | feat(iroh): re-export noq::poll_driver for FFI consumers |
| `ddac9295eb` | chore: add docs/aster/ to gitignore for internal review docs |
| `0b0fb7cc3a` | fix(socket): throttle transport recv-error logging to prevent log flood |
| `0b28528025` | chore: run cargo fmt after iroh 1.0.1 patch port |
| `5cd388cb76` | fix(socket): reach a remote that restarted elsewhere while an old connection is open |
| `d6ba982d24` | fix(socket): derive the stateless reset key from the endpoint's secret key |
| `7a22578614` | fix(net_report): an IPv6 path that drops UDP no longer holds the first report |
| `517dc3892b` | fix(iroh): select paths by minimum RTT |
| `41550a56c2` | fix(iroh): match the selected path by remote address on every connection |
| `bc78a376b6` | feat: default to aws-lc-rs instead of ring |
| `7b64c812d7` | fix: constrain aws-lc-rs kx groups to X25519 until the PQ canary |
| `f6046a43e7` | fix(tls): adapt AWS-LC provider wiring to iroh 1.6 |
| `354306a447` | chore: release iroh 1.6.1001 on noq 1.6.1001 |
| `37aa6dccee` | build: pin noq 1.6.1002 |
| `ac0ad51733` | feat(tls): pq-only and pq-preferred rustls providers |
| `a7babd6c08` | feat(iroh): pq-only peers and an infrastructure crypto provider |
| `90092cd2a3` | test(iroh): key exchange policy of peers and infrastructure |
| `5cef492d14` | chore: release iroh 1.6.1002 on noq 1.6.1002 |

### `upgrade/iroh-v1.5.0` stack

Cut from the upstream tag `v1.5.0` (`ea3bbb6ab4`): nine patch commits, each carrying a trailer that names a published commit, and one release commit; then one further patch and the 1.5.1002 release commit. Upstream 1.5.0 carries version 1.5.0, below Aster's series, so the first Aster release on this base is 1.5.1001. The release commit sets every workspace member (iroh-base, iroh-dns, iroh-dns-server, iroh-relay, iroh, iroh-bench) and the sibling and noq requirements to 1.5.1001; the only remaining `1.5.0` in a manifest is the unrelated `assert_matches = "1.5.0"`.

| Commit | Subject | Source |
|---:|---|---|
| `55adb3be94` | feat(iroh): re-export noq::poll_driver for FFI consumers | `-x` of `b5afe1aa30` (row 4) |
| `16d39e1116` | chore: add docs/aster/ to gitignore for internal review docs | `-x` of `5e92f80704` |
| `69a7692506` | fix(socket): throttle transport recv-error logging to prevent log flood | `-x` of `52e3ef017c` (row 5) |
| `03abc519aa` | chore: run cargo fmt after iroh 1.0.1 patch port | `-x` of `6db27d8eeb` |
| `0baf11aff8` | fix(socket): reach a remote that restarted elsewhere while an old connection is open | `-x` of `fc873f0b45` (row 30) |
| `d9a7edc1dc` | fix(socket): derive the stateless reset key from the endpoint's secret key | `-x` of `ff98745bb6` (row 32) |
| `37a1be7266` | fix(net_report): an IPv6 path that drops UDP no longer holds the first report | `-x` of `afd7ef6446` (row 44) |
| `0c0f956dc2` | fix(iroh): select paths by minimum RTT | `-x` of `26337cd65c` (row 46) |
| `54ffc7df7f` | fix(iroh): match the selected path by remote address on every connection | `-x` of `303f6f1aa8` (row `route-match-ignores-local`) |
| `b010df8a65` | chore: release 1.5.1001 on noq 1.5.1001 | new: row 3 (noq 1.5.1001 `819373fa`, patch block and lock) with the 1.5.1001 release; every crate 1.5.1001 (tag `aster-iroh-v1.5.1001`) |
| `22c711d9c7` | fix(iroh): require the iroh-relay that ships with this iroh | `-x` of `e80efbef3f` (row `relay-requirement`); conflict in `iroh/Cargo.toml` resolved to this workspace's 1.5.1001 |
| `b0fac795ec` | chore: release 1.5.1002 on noq 1.5.1001 | every crate 1.5.1002, sibling requirements 1.5.1002, noq unchanged (tag `aster-iroh-v1.5.1002`) |
| `ac77c66396` | feat: default to aws-lc-rs instead of ring (row 33, `-x` of `ceaa23c978`) | tls defaults move to aws-lc-rs across iroh, iroh-relay, iroh-dns-server and iroh-bench |
| `cedd2e0fb7` | chore: release 1.5.1003 on noq 1.5.1002 | every crate 1.5.1003, noq requirements 1.5.1002 at `1c5f80cf` (tag `aster-iroh-v1.5.1003`) |

### `upgrade/iroh-v1.4.1` stack

Upstream 1.4.1 plus row 44 publishes as 1.4.2001 under the version rule, set by the release commit `0739c25975`. Upstream 1.4.1 over 1.4.0 is a `rustls-webpki` lock bump (0.103.16), more generous test timeouts and changelog fixes; every row cherry-picked cleanly.

| Commit | Subject | Source |
|---:|---|---|
| `11841e1bda` | feat(iroh): re-export noq::poll_driver for FFI consumers | `-x` of `b5afe1aa30` (row 4) |
| `04bd422b07` | chore: add docs/aster/ to gitignore for internal review docs | `-x` of `5e92f80704` |
| `670c4eaefc` | fix(socket): throttle transport recv-error logging to prevent log flood | `-x` of `52e3ef017c` (row 5) |
| `953fac4ec3` | chore: run cargo fmt after iroh 1.0.1 patch port | `-x` of `6db27d8eeb` |
| `e39a944bfa` | build: resolve noq from the Aster 1.4.0 fork | `-x` of `a95b697111` (row 3) |
| `acf846d454` | fix(socket): reach a remote that restarted elsewhere while an old connection is open | `-x` of `fc873f0b45` (row 30) |
| `0c20477559` | fix(socket): derive the stateless reset key from the endpoint's secret key | `-x` of `ff98745bb6` (row 32) |
| `c31e1b7fcc` | build: resolve noq from the Aster 1.4.1 fork | `-x` of `41ec78b103` (row 3) |
| `b0c53b8cae` | build: resolve noq from the Aster 1.4.2 fork | `-x` of `91a92aa02b` (row 3) |
| `68b684ea36` | fix(net_report): an IPv6 path that drops UDP no longer holds the first report | `-x` of `afd7ef6446` (row 44; tag `aster-iroh-v1.4.1`, superseded, never published) |
| `0739c25975` | chore: release 1.4.2001 under the fork version rule | new (tag `aster-iroh-v1.4.2001`) |
| `6e08c6b200` | fix(iroh): select paths by minimum RTT | `-x` of `26337cd65c` (row 46) |
| `34ad5b111e` | chore: release 1.4.2002 on noq 1.4.3 | new (superseded before tagging: required noq 1.4.3, outside the fork version rule; never tagged or published) |
| `9ba1447d2a` | chore: require noq 1.4.1001 under the fork version rule | new (row 3: requires noq 1.4.1001 and pins `379f73677c`; every crate 1.4.2002; tag `aster-iroh-v1.4.2002`) |
| `456ceb374e` | fix(iroh): match the selected path by remote address on every connection | `-x` of `303f6f1aa8` (row `route-match-ignores-local`) |
| `370b544341` | chore: release 1.4.2003 on noq 1.4.1002 | new (row 3: requires noq 1.4.1002 and pins `4e193fb2d`; every crate 1.4.2003; tag `aster-iroh-v1.4.2003`) |

Historical: before the 2026-10-20 model, ledger and manifest docs commits were made on `upgrade/iroh-v1.3.0` after the tags, so the tags stayed code-only; they are still there (branch tip `5c18d4b041`, past the `aster-iroh-v1.3.2` tag `a4a9a76b01`). The ledger and `docs/aster-fork-manifest.toml` are not on the upstream base; they were carried over from `upgrade/iroh-v1.0.1` (tip `4b7e53fb8b`, which keeps the full 1.0.1-wave docs history), with the manifest restarted from the Aster repository's more current `iroh-fork-manifest.toml`. Under the current model the ledger lives only on `main`, the manifest only in the Aster repository as `iroh-fork-manifest.toml` (the only copy), and the copies on the upgrade branches are no longer updated.

## Patches

Row numbers are stable patch ids shared across Aster's iroh-family forks (iroh, iroh-blobs, iroh-docs, iroh-gossip, iroh-util, noq), so a commit message that says "row 30" resolves here.

| Id | Topic branch | What | Why / what in Aster depends on it | Commits (topic / upgrade) | Status | Conflict or porting notes |
|---|---|---|---|---|---|---|
| 3 | none recorded (original commit `7793d702a5`) | `[patch.crates-io]` entries in the root `Cargo.toml` for `noq`, `noq-udp` and `noq-proto`, pointing at the Aster noq fork (originally `https://github.com/aster-rpc/noq`, now `https://forge.emrul.dev/Aster/noq.git`) at an explicit rev; on 1.3.2 the manifests also required noq/noq-proto/noq-udp 1.3.2; upstream 1.4.0 itself requires noq 1.4.0, so row 3 is again only the patch block and lock. | iroh must build against the noq fork that contains `read_into` and `poll_driver` (noq fork rows 1 and 2) and, since 1.3.1/1.3.2, the `read_to_end` and stateless-reset fixes. | `7793d702a5` (original) / `0a70368262` (noq 1.3.0, Forgejo rev `67c13644…`), `1974e95825` (noq 1.3.1), `34136dc353` (noq 1.3.2, `-x` of `a9088cf6f8`) on `upgrade/iroh-v1.3.0`; `a95b697111` (noq 1.4.0; `Cargo.toml`, `Cargo.lock`), `41ec78b103` (noq 1.4.1, `aster-iroh-v1.4.0-p1`) and `91a92aa02b` (noq 1.4.2, `aster-iroh-v1.4.0-p2`) on `upgrade/iroh-v1.4.0`; `c31e1b7fcc` (noq 1.4.1) and `b0c53b8cae` (noq 1.4.2) on `upgrade/iroh-v1.4.1`; `9ba1447d2a` (noq 1.4.1001, with the 1.4.2002 release; its predecessor `34ad5b111e` named noq 1.4.3 and was superseded before tagging), `370b544341` (noq 1.4.1002, with the 1.4.2003 release); `b010df8a65` on `upgrade/iroh-v1.5.0` (noq 1.5.1001, `819373fa`; the patch block, versions and lock are all in the 1.5.1001 release commit, as `34ad5b111e` did on 1.4.x) | carried; carried onto `upgrade/iroh-v1.5.0` (1.5.1001, `aster-iroh-v1.5.1001`) | Low conflict risk. Keep until upstream noq contains equivalent APIs. Pin an explicit fork rev or tag, never a floating branch. On the 1.3.0 port upstream had appended `[workspace.metadata.cargo-semver-checks.lints]` where the old patch block lived; the new `[patch.crates-io]` follows it, both kept. Regenerate `Cargo.lock` with `cargo update -p noq -p noq-proto -p noq-udp` and check all three resolve from `git+https://forge.emrul.dev/Aster/noq.git?rev=…`. | On 1.5.0 the block names noq by git rev (`819373fafcd4a21aaf5a81352224218caa462b44`, tag `aster-noq-v1.5.1001`); the lock was refreshed with `cargo update -p noq -p noq-proto -p noq-udp` only, which moved the three crates from crates.io 1.5.0 to the git rev at 1.5.1001 (`patch.unused` 0 before and after the tests). Since 1.5.1003 (the 2026-12-03 ring-removal wave) the block named noq `1c5f80cf` (1.5.1002, tag `aster-noq-v1.5.1002`); since 1.7.1001-p1 it named `7f499557a` (1.7.1002, tag `aster-noq-v1.7.1002`); since 1.7.1001-p2 it names `71a6469cd` (1.7.1003, tag `aster-noq-v1.7.1003`). A stale lock silently ignores a higher-version patch, so check `grep -c patch.unused Cargo.lock` is 0.
| 4 | none recorded (original commit `a6c4e1a2fc`) | Re-exports `noq::poll_driver` as `iroh::poll_driver`. File: `iroh/src/lib.rs`. | Lets Aster FFI consumers reach the poll driver through the iroh dependency instead of importing noq directly. | `a6c4e1a2fc` (original) / `4eb058f729` on `upgrade/iroh-v1.4.0`, `11841e1bda` on `upgrade/iroh-v1.4.1` (`-x` of `b5afe1aa30`); on `upgrade/iroh-v1.5.0`: `55adb3be9` | carried; carried onto `upgrade/iroh-v1.5.0` (1.5.1001, `aster-iroh-v1.5.1001`) | Low conflict risk, usually one export line near `pub use endpoint::{Endpoint, RelayMode};`. Requires the noq `poll_driver` patch. |
| 5 | `fix/windows-busy-loop` (based on `v1.0.0`) | `Transports::poll_recv` throttles the per-transport recv-error log: the first error, then 1 in 256 with a `count=` field, reset on any successful recv, via `should_log_recv_error` + `recv_error_log_tests`. File: `iroh/src/socket/transports.rs`. | Defence in depth against recv-error log floods. It was written for the Windows `WSAECONNRESET` busy-loop (root-caused and fixed upstream in noq 1.0.1) and keeps any future recv-error storm from flooding logs. | `022676dabb` / `f0d154aca9` (1.0.0 line), `4114c449c5` (`upgrade/iroh-v1.0.1`), `52e3ef017c` (`upgrade/iroh-v1.3.0`), `b4701c812e` (`upgrade/iroh-v1.4.0`), `670c4eaefc` (`upgrade/iroh-v1.4.1`); on `upgrade/iroh-v1.5.0`: `69a769250` | carried (partly absorbed upstream); carried onto `upgrade/iroh-v1.5.0` (1.5.1001, `aster-iroh-v1.5.1001`) | Low conflict risk. Check each upstream release for native throttling. iroh 1.0.3 (`9f951b216b`, "reduce warn logs") lowered the log from `warn!` to `debug!` but added no throttle, so a sticky error still logs on every poll at debug level. Since 1.3.0 the throttle logs at `debug!` with upstream's `transport = %$transport` field. The 1.3.0 port conflict and its resolution are in History. Test: `cargo test -p iroh --lib recv_error_log_tests`. |
| 30 | `fix/new-connection-selected-path` (based on `1974e95825`, not on the upstream tag) | While any connection to a remote stayed open, `RemoteStateActor` sent a new connection's handshake datagrams only to the path selected for the older connection (`handle_msg_send_datagram`), skipped address lookup while a path was selected (`trigger_address_lookup`), and cleared `selected_path` only when the last connection closed (`handle_connection_close`). A remote killed without CONNECTION_CLOSE that came back with the same key on another relay or port stayed unreachable, even with the new address in the `EndpointAddr`. Now handshake datagrams go to the selected path first and then to every other known path; `ResolveRemote` starts lookup unless one is running; and `select_path` (now also run on every connection close) drops a selected path that no connection still has open. File: `iroh/src/socket/remote_map/remote_state.rs`. | Aster restart/reconnect (Aster repository, `docs/_internal/investigations/2026-10-15-restart-reconnect.md`, root cause 1): a peer restarted on a new port or relay is dialable at once instead of after 30–95 s or never. Loopback probe: new-port Docs recovery 0.4–0.8 s (was never, in 2 of 3 runs). | `26a476cee1` / `fc873f0b45`, released as 1.3.1 at `32d0a63fff`; `8b8ccc6359` (`-x` of `fc873f0b45`) on `upgrade/iroh-v1.4.0`, `acf846d454` on `upgrade/iroh-v1.4.1`; on `upgrade/iroh-v1.5.0`: `0baf11aff` | carried; carried onto `upgrade/iroh-v1.5.0` (1.5.1001, `aster-iroh-v1.5.1001`) | **Stand-in for upstream n0-computer/iroh#4600 (related #4050, #4531, PR #4435). Drop when a released iroh containing the upstream fix for #4600 is pinned; re-run the restart probe to confirm.** Cost: every `connect()` to an already-connected remote now starts an address lookup (pkarr/DNS) unless one is running. Low conflict risk outside `remote_state.rs`; upstream #4551 (1.4.0) changed `remote_state.rs` and merged cleanly beside it. flub's happy-eyeballs refinement (selected-path head start, cancel lookup on `AddConnection`) was deliberately left out. Tests: three loopback repros in `remote_state::tests` (new relay, new port, new port via lookup) fail before and pass after; ablations show each of the three changes is needed. |
| 32 | `fix/deterministic-reset-key` (based on `32d0a63fff`, not on the upstream tag) | The stateless reset key (`socket.rs`, was `Blake3HmacKey::new(rand)`) and noq's `HashedConnectionIdGenerator` key were random per process, so a restarted endpoint dropped its predecessor's CIDs as invalid and could not sign a token the peer accepts. `noq_endpoint_config` now derives both from the secret key with BLAKE3 `derive_key` (contexts "iroh stateless reset key v1" and "iroh connection id key v1"); neither is the signing key. Trade-off, documented in code: whoever holds the secret key can reset the endpoint's connections, but could already impersonate it. Files: `iroh/src/socket.rs`, `iroh/src/tls/misc.rs`. (The noq 1.3.2 re-pin that travelled with it on 1.3.x, `Cargo.toml`, `Cargo.lock` and `iroh/Cargo.toml`, is row 3.) | Root cause 2 of the same investigation: a peer restarted on the same port or relay now resets the old connections on their next packet instead of after 30 s. Loopback probe, same port: blob recovery 31.6 s → 1.6 s (median); gossip after a 15 s outage 32.1 s → 16.1 s (≈1 s after restart). A restart on a new port is not helped (nothing answers on the old port); root cause 3 (blob-pool eviction, iroh-util row 33 and iroh-blobs row 34) covers that case. Needs noq fork row 31. | `a55b87cc72` / `ff98745bb6`, released as 1.3.2 at `a4a9a76b01` (with the row 3 re-pin `34136dc353`, `-x` of `a9088cf6f8`); `261ad623da` (`-x` of `ff98745bb6`) on `upgrade/iroh-v1.4.0`, `0c20477559` on `upgrade/iroh-v1.4.1`; on `upgrade/iroh-v1.5.0`: `d9a7edc1d` | carried; carried onto `upgrade/iroh-v1.5.0` (1.5.1001, `aster-iroh-v1.5.1001`) | **Aster's own: no upstream equivalent. Keep unless upstream adopts a stable reset key.** Low conflict risk (endpoint config construction in `Socket::spawn`). Tests: `socket::stateless_reset_tests`: a key-derivation unit test plus same-port, same-relay and relay-then-direct kill-without-close restarts; the old connection closes with `ConnectionError::Reset` about 1 ms after its next packet (2 s bound). With a random reset key or random CID key all three time out. On noq 1.3.1 relay-then-direct fails (about 4.8 s, until a packet on the relay path). iroh lib 137 (1 ignored) single-threaded, integration 1, clippy (workspace all-targets, and `-p iroh --all-features --tests`) and fmt clean. |
| 33 | `defaults-aws-lc` (based on `v1.5.0`, the upstream tag) | Default TLS feature sets move from ring to aws-lc-rs: `iroh`'s default and `iroh-relay`'s default and `server` features use `tls-aws-lc-rs`; `iroh-dns-server` defaults to `aws-lc-rs`; `iroh-bench` the same. `iroh-relay`'s binary and test helpers install the crate's feature-selected `tls::default_provider()` instead of hardcoding ring (main.rs, quic.rs, server.rs, http_server.rs, testing.rs, relay_axum/relay_hyper tests), and `iroh-dns-server` gains the same feature-selected `default_provider()`. `rcgen` and `tokio-rustls-acme` go `default-features = false` with provider features mapped onto `tls-ring`/`tls-aws-lc-rs` (acme's `AcmeConfig::new` needs `tls-webpki-roots`); both backend paths stay buildable. Files: `iroh/Cargo.toml`, `iroh-relay/Cargo.toml`, `iroh-relay/src/{main.rs,quic.rs,server.rs,server/http_server.rs,server/testing.rs}`, `iroh-relay/tests/{relay_axum.rs,relay_hyper.rs}`, `iroh/bench/{Cargo.toml,src/noq.rs}`, `iroh-dns-server/{Cargo.toml,src/lib.rs,src/main.rs,src/http.rs,src/http/tls.rs}`. | D4 of the FIPS investigation: ring leaves every Aster artifact's normal graph (2026-12-02 evaluation). iroh is the middle of the wave's stack (noq 1.5.1002 below, Salvo 1.2.2003 above); the relay binary previously installed ring as the process default. `tls-ring` stays opt-in and both paths must keep compiling. | `ceaa23c978` (topic) / `-x` onto `upgrade/iroh-v1.5.0` + release `cedd2e0f` | carried (1.5.1003, `aster-iroh-v1.5.1003`) | Feature-only edits plus provider call sites, no protocol changes. Validation: iroh lib 142 passed (1 ignored) single-threaded; iroh-relay 17 (default) + 102 (`--features server`); iroh-dns-server 4 suites; clippy and fmt clean. Aster's ring-graph gate keeps ring out of every artifact's normal graph. On 1.7.0 (`a33ec21ae9`, topic `defaults-aws-lc-v1.7.0`): upstream now has `tls-ring-ml-kem` as its default and its own feature-selected providers in the relay (`tls::default_provider`, aws-lc-rs over ring) and the DNS server (`http::tls::crypto_provider`), so this row keeps only the defaults: `iroh` and `iroh-relay` default to `tls-aws-lc-rs` (relay `server` keeps upstream's `platform-verifier`), `iroh-dns-server` uses upstream's feature names with `default = ["tls-aws-lc-rs"]`, and `rcgen`/`tokio-rustls-acme` stay `default-features = false` with their backend features mapped. The DNS server's own `default_provider()` and the relay and DNS binaries' `install_default` are gone: upstream passes the provider explicitly everywhere. 1.6's DNS server mapping lacked `tokio-rustls-acme`'s backend feature, so `iroh-dns-server` did not compile; it maps `tokio-rustls-acme/tls-ring` and `/tls-aws-lc-rs` now (28 tests pass). The `iroh` normal dependency tree has no `ring`; `iroh-dns-server` still pulls it through axum-server, hickory and reqwest defaults. |
| 35 | `feat/pq-key-exchange` (based on `354306a447`, 1.6.1001; rows 35 and 36 share the topic) | `iroh-relay` `tls::pq_only_provider()` offers only `X25519MLKEM768`; `tls::pq_preferred_provider()` offers `X25519MLKEM768` then `X25519`. `default_provider()` is now the pq-preferred one, and it wins over ring when both backends are enabled, because ring has no ML-KEM. The relay and DNS servers offer the hybrid and still serve X25519-only clients. This replaces row 33's X25519-only key exchange constraint (`7b64c812d7`). Files: `iroh-relay/src/tls.rs`, `iroh-relay/src/main.rs`, `iroh-relay/src/server/testing.rs`, `iroh-dns-server/src/lib.rs`, `iroh/src/tls.rs`. | Aster's post-quantum key exchange wave: peers must negotiate the hybrid, while infrastructure that cannot speak it yet (relays, DNS, pkarr) keeps working. The X25519-only constraint was a stopgap until noq answered a split ClientHello rejection (noq row 34). | `ac0ad51733` / same commit on `upgrade/iroh-v1.6.0`, released as 1.6.1002 at `5cef492d14` | carried (1.6.1002, `aster-iroh-v1.6.1002`) | Requires noq 1.6.1002 (`37aa6dccee` pins it). A consumer that wanted the old X25519-only offer now sets it with its own provider. On 1.7.0 (`a91507792e`, topic `feat/pq-key-exchange-v1.7.0`): upstream #4757/#4760/#4765 made `default_provider()` prefer `X25519MLKEM768` (aws-lc-rs with `prefer-post-quantum`, or ring with `tls-ring-ml-kem`), made aws-lc-rs win over ring, and moved the relay and DNS servers onto it, so this row keeps upstream's `default_provider()` (which still offers the NIST curves after X25519) and adds only `pq_only_provider()` and `pq_preferred_provider()` (hybrid, then X25519 only) plus `self_signed_tls_certs_and_config_with_provider`. Both providers now also build on ring with `tls-ring-ml-kem`, using noq's pure Rust `X25519MLKEM768`. |
| 36 | `feat/pq-key-exchange` (same topic as row 35) | `presets::Minimal` sets the peer provider to `pq_only_provider()` and the infrastructure provider to `pq_preferred_provider()`. New `EndpointBuilder::infrastructure_crypto_provider` feeds the one `ClientConfig` shared by the DNS resolver, relay actor, QAD, net report and pkarr clients; unset, it follows the peer provider. With only `tls-ring` the presets cannot satisfy the peer policy, so bind fails with `BindError::PostQuantumUnavailable`; an explicit `crypto_provider` after a preset clears that. New `Connection::negotiated_key_exchange_group()` reports the group a handshake used. Tests (`iroh/src/endpoint/key_exchange_tests.rs`, `90092cd2a3`): default peers negotiate `X25519MLKEM768`; an X25519-first and a `SECP256R1MLKEM768`-first client reach it through a HelloRetryRequest; a classical-only peer is refused with a `handshake_failure` alert in both directions; infrastructure falls back to X25519 against an X25519-only relay, while a pq-only infrastructure provider is refused. Files: `iroh/src/endpoint.rs`, `iroh/src/endpoint/connection.rs`, `iroh/src/endpoint/presets.rs`, `iroh/src/socket.rs`, `iroh/src/test_utils.rs`, `iroh/bench/src/noq.rs`, `iroh/examples/pq-only-key-exchange.rs`. | Aster's `AsterConfig` key exchange policies (peers and infrastructure) set these providers; Salvo's `KeyExchangePolicy` is the HTTP counterpart. | `a7babd6c08`, `90092cd2a3` / same commits on `upgrade/iroh-v1.6.0`, released as 1.6.1002 at `5cef492d14` | carried (1.6.1002, `aster-iroh-v1.6.1002`) | Public API additions only, plus a behaviour change: a ring-only build no longer binds through the presets. Depends on row 35. On 1.7.0 (`d6b06aea77`): the presets give the pq-only peer provider and the pq-preferred infrastructure provider whenever `tls-aws-lc-rs` or `tls-ring-ml-kem` is enabled; only plain `tls-ring` binds with `BindError::PostQuantumUnavailable`. Upstream's `crypto_provider` doc example (restrict every connection to the hybrid) is not carried: with the separate infrastructure provider it would not restrict relays. Tests: `24b14364e6`. |
| 44 | `fix/net-report-v6-grace` (based on `v1.4.0`) | QAD (`spawn_qad_probes`) returned only once at least one IPv6 probe had finished, if any were started, and HTTPS probe results are read only after it returns. On a host whose IPv6 routes drop UDP (macOS VPN `utun` tunnels: HTTPS over IPv6 works, UDP to relay port 7842 does not), every IPv6 probe ran out `PROBES_TIMEOUT` (3 s), so the first report, and with it the home relay, came 3 s after bind. Now, once IPv4 has `enough_relays` reports, IPv6 has `QAD_V6_GRACE` (250 ms from the first IPv4 report); and when IPv6 QAD produced no report, `have_enough_reports` judges the report as IPv4-only instead of waiting for an HTTPS probe to every relay. A later report probes IPv6 again. Files: `iroh/src/net_report.rs`, `iroh/src/net_report/defaults.rs`. | Aster waits for `Endpoint::online()` at node start (`build_node_endpoint`), so every node start on such a host took 3.1 s (ax cold broker, 2026-10-25). Measured on that host, default relays: `bind` → `online()` 3.08–3.10 s → 0.47–0.49 s. Test `net_report::tests::ipv6_udp_blackhole_does_not_hold_the_report` (IPv6 to a UDP socket that never answers, HTTPS to a silent TCP listener): 3.00 s before, 0.26 s after; it fails with either half of the fix removed. | `afd7ef6446` / `68b684ea36` on `upgrade/iroh-v1.4.1`, released as 1.4.2001 at `0739c25975`; on `upgrade/iroh-v1.5.0`: `37a1be726` | carried; carried onto `upgrade/iroh-v1.5.0` (1.5.1001, `aster-iroh-v1.5.1001`) | **Stand-in for upstream n0-computer/iroh#4049** ("server startup time dominated by timeouts from QADv6", macOS with a ULA-only IPv6 address; open, no linked PR as of 2026-10-25). Drop when a released iroh fixes it. Draft PR #4400 (streaming net report) rewrites this area without targeting it; related #4077 (raise the 3 s probe timeout, which would lengthen this stall without the patch) and #3971 (HTTPS results dropped by `have_enough_reports`). Self-contained in `Client::get_report` and `spawn_qad_probes`; check upstream for any change to the QAD early-abort condition or `have_enough_reports`. Test: `cargo test -p iroh --lib net_report::tests::ipv6_udp_blackhole`. |
| 46 | `fix/select-path-by-min-rtt` (based on `0739c25975`, the 1.4.2001 release) | `BiasedRttPathSelector` and `check_connections` compare each path's minimum RTT (`PathStats::min_rtt`) instead of its smoothed RTT. Files: `iroh/src/socket/biased_rtt_path_selector.rs`, `iroh/src/socket/remote_map/remote_state.rs`. | The smoothed RTT of the selected path includes its own bulk-transfer queue, so a freshly validated sibling path with an idle queue looked faster and the selector switched paths in the middle of a transfer. Lima, two equal links: the old build switched mid-transfer in 2 of 3 trials, the new build in 0 of 3. Requires noq fork row `path-stats-min-rtt` (noq 1.4.1001, formerly 1.4.3). | `26337cd65c` / `6e08c6b200` on `upgrade/iroh-v1.4.1`, released as 1.4.2002 at `9ba1447d2a`; on `upgrade/iroh-v1.5.0`: `0c0f956dc` | carried (1.4.2002, `aster-iroh-v1.4.2002` once tagged); carried onto `upgrade/iroh-v1.5.0` (1.5.1001, `aster-iroh-v1.5.1001`) | Low to medium conflict risk in the path selector and the `check_connections` comparison in `remote_state.rs`. Port after row 3 so noq exposes `PathStats::min_rtt`. Drop when a released iroh selects paths by a queue-independent RTT. |
| 47 | `fix/refused-connection-log` (based on `e0ee9db02f`, 1.7.1001-p2) | The router logs a refused incoming connection with its source: `from` (address, or relay URL), `claimed_id` (what the relay says, not proven), `unlogged` and `total`. For each reason (accepting, handshake, ALPN, handler) a remote is logged once in a window and only a bounded number of remotes; the rest is counted. A remote's port does not make it another one. Files: `iroh/src/protocol.rs`, `iroh/src/protocol/refusals.rs`. | One peer that kept dialing wrote a warning for each attempt and did not say where it came from. The reason is in the message only, not in a field. | None | New in 1.7.1002 | Low conflict risk: a call at each refusal in `handle_connection`, and a file of its own. Drop when a released iroh bounds these warnings and names the remote. |
| `route-match-ignores-local` | `fix/route-match-ignores-local` (based on `v1.4.1`) | `apply_selected_path` forced the exact four-tuple (local address included) onto every connection. A connection dialled after a VPN switch opened the selected tuple, saw noq migrate it, closed it as redundant and reopened it in a loop. Now IP paths match on remote address when opening, keeping and marking the selected path, and only the kept path is `Available`. File: `iroh/src/socket/remote_map/remote_state.rs`. | On macOS a VPN that takes the routes (0.0.0.0/1 and 128.0.0.0/1) over Wi-Fi makes the kernel send from the tunnel address whatever source noq pins; new connections opened and closed a path thousands of times a second (about 2,600 paths opened in 10 s before; 1 after). Tests: patchbay `vpn_routes_over_wifi_{client,server}_{dials,accepts}`; the `accepts` variants also need noq fork row `handshake-local-address` (noq 1.4.1002). | `303f6f1aa8` / `456ceb374e` on `upgrade/iroh-v1.4.1`, released as 1.4.2003 at `370b544341`; on `upgrade/iroh-v1.5.0`: `54ffc7df7` | carried (1.4.2003, `aster-iroh-v1.4.2003` once tagged); carried onto `upgrade/iroh-v1.5.0` (1.5.1001, `aster-iroh-v1.5.1001`) | Low to medium conflict risk in `remote_state.rs`, near row 30 and row 46. Validation: `cargo test -p iroh --all-features --lib -- --test-threads=1`: 144 passed, 1 ignored; patchbay suite (Linux userns): 67 passed, 11 ignored (upstream-ignored), 0 failed. |
| `relay-requirement` | `fix/iroh-relay-requirement` (based on `v1.5.0`) | iroh's `iroh-relay` requirement (normal and dev) and iroh-bench's `iroh` requirement name the version the workspace ships instead of upstream's stale `1.4.2`. File: `iroh/Cargo.toml`, `iroh/bench/Cargo.toml`. | Upstream iroh 1.5.0 declares `iroh-relay ^1.4.2` but uses `iroh_relay::http::RELAY_PROBE_RELATIVE_PATH` (`net_report/reportgen.rs`), which only iroh-relay 1.5 has. A consumer whose lock held iroh-relay 1.4.2003 kept it through `cargo update -p aster` (portal-sync and portal_desktop, 2026-11-24) and iroh failed to compile: `E0432 unresolved import iroh_relay::http::RELAY_PROBE_RELATIVE_PATH`, reproduced from the registry with iroh =1.5.1001 and iroh-relay =1.4.2003. | `e80efbef3f` / `22c711d9c7` on `upgrade/iroh-v1.5.0`, released as 1.5.1002 at `b0fac795ec` | Dropped on v1.6.0 as absorbed by upstream `9432590936`. | Upstream v1.6.0 sets matching sibling minimums for both iroh-relay edges and the benchmark's iroh edge. Continue checking sibling requirements when re-versioning the workspace. |

Bookkeeping and documentation commits (not needed at runtime):

| Commits | Files | Purpose | Status |
|---|---|---|---|
| `a4efd34a28` (original) / `177dbc544c` on `upgrade/iroh-v1.4.0` (`-x` of `5e92f80704`) | `.gitignore` | Ignores `docs/aster/` internal review docs. | carried. Optional; keep while internal audit/roadmap docs stay local. |
| `32921714bb` / `ee5de0e3c0` on `upgrade/iroh-v1.4.0` (`-x` of `6db27d8eeb`) | `iroh/src/lib.rs` | `cargo fmt` after the patch port. | carried |
| `77a68a5477` | `README.md` | Aster fork overview and contribution table. | Not on `upgrade/iroh-v1.3.0` or `upgrade/iroh-v1.4.0`. Replaced by the `main` README preamble under the current model; if reused, refresh contribution rows rather than preserving stale "Pending" statuses. |

### Upstreamed or dropped

No iroh patch has been upstreamed or dropped. Related upstream changes:

- iroh 1.0.3 (`9f951b216b`) partly overlaps row 5 (log level only, no throttle); row 5 is still carried.
- The 1.0.1-wave noq pin commits `a9c547549e`, `ae7e3ae989`, `c29bcd6ce2`, `5228d64d91` and `b15ae80713` were replaced by `0a70368262` in the 1.3.0 port (row 3 re-expressed, not dropped).

### Closed security-review branches

These topic branches came from an April 2026 security review. The fixes from that review that held up were merged upstream, so these branches are not carried on the upgrade branch. They are kept for reference.

| Branch |
|---|
| `fix/0rtt-expect` |
| `fix/accept-rate-limit` |
| `fix/integer-arithmetic` |
| `fix/max-incoming` |
| `fix/no-resume-unwind` |
| `fix/relay-addr-trust-doc` |

## Porting to a new upstream release

Order across the iroh family:

1. Port the noq fork first (its patches feed row 3 and row 4 here).
2. Port the iroh patches that depend on the noq fork (this repository).
3. Port iroh-blobs, iroh-docs, iroh-gossip and iroh-util, including their dependency patch blocks. Those blocks name iroh by revision, so re-pin in dependency order noq → iroh → iroh-blobs → iroh-docs / iroh-gossip.
4. Reapply optional docs/`.gitignore` patches where useful.
5. Update the root `[patch.crates-io]` revs in the Aster repository to the new fork commits.
6. Update `iroh-fork-manifest.toml` in the Aster repository (the only copy), and this ledger's Current release section on `main` (merge upstream `main` first).

Before touching branches:

1. Read the upstream release notes and changelog for the target tag.
2. Inspect the range from the previous base, e.g. `git log --oneline v1.0.0-rc.0..v1.0.0-rc.1` and `git diff --stat` over the same range.
3. For each patch decide: keep, drop because upstream absorbed it, or rewrite because the APIs it touches changed. In particular check upstream #4600 (row 30), any stable reset key (row 32) and native recv-error throttling (row 5).

Port:

```bash
git fetch --all --tags --prune
git push origin <upstream-tag>          # mirror the upstream tag (e.g. v1.4.0) to the forge
git switch -c upgrade/iroh-v<upstream version> <upstream-tag>
git cherry-pick -x 55adb3be94 16d39e1116 69a7692506 03abc519aa
# row 3: re-point [patch.crates-io] at the new noq fork commit, then
cargo update -p noq -p noq-proto -p noq-udp   # targeted; revert unrelated lock churn
git commit -am "build: resolve noq from the Aster <noq version> fork"
git cherry-pick -x 0baf11aff8            # row 30, unless upstream fixed #4600
git cherry-pick -x d9a7edc1dc            # row 32
git cherry-pick -x 37a1be7266            # row 44, unless upstream fixed #4049
git cherry-pick -x 0c0f956dc2            # row 46 (needs noq 1.4.1001 or later for PathStats::min_rtt)
git cherry-pick -x 54ffc7df7f            # row route-match-ignores-local (the accepts tests need noq 1.4.1002 or later)
# replay commits whose -x lines already name published commits as they are; do not add
# another -x that would name an unpublished trial commit
# version bump, only if the version rule requires it (Aster's registry has already
# served <upstream version> or higher in the series): set the iroh crates to the next
# patch above Aster's highest published, then
git commit -am "chore: release <published version>"
git push origin upgrade/iroh-v<upstream version>
# do not tag yet: tag after the consumer trial (below)
```

Prefer `cherry-pick -x`. If a patch no longer applies, treat the "What" and "Conflict or porting notes" columns as the specification. Published `upgrade/*` branches and tags are never rewritten; a failed attempt is superseded by new commits and a new version. After the 1.3.0 port the downstream lockfiles did not inherit upstream's rustls fix automatically (see History); in the Aster repository, after each port update every crate `cargo audit` flags that has a fixed release (`cargo update -p <crate>`).

An Aster-only fix on the current base is a topic branch based on the upstream release tag (or on the commit of the patch it builds on, as rows 30 and 32 were), cherry-picked `-x` onto the current upgrade branch, followed by a version-bump commit to the next patch above Aster's highest published version (the release commits for 1.3.1 and 1.3.2 followed rows 30 and 32). A re-pin without a code change (for example moving row 3 to a new noq commit) is a commit on the current upgrade branch with no version bump, tagged `aster-iroh-v<current version>-p<n>` after the consumer trial (as `aster-iroh-v1.3.0-p1` was).

Validate in this repository:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p iroh --all-features --tests -- -D warnings
cargo test -p iroh --all-features --lib -- --test-threads=1
cargo test -p iroh --lib recv_error_log_tests
cargo test -p iroh --test integration
```

Use `--test-threads=1`: in the rc.1 port the default threaded `cargo test -p iroh --all-features` hit a SIGSEGV in the lib test binary while the named tests passed individually and the full run passed single-threaded; treat it as a threaded/local-interface upstream test issue before relying on the default command in CI. Patchbay tests are Linux-only.

Whenever iroh moves, re-pin the iroh-docs fork's own `[patch.crates-io]` to the same revisions and run its full suite (`cargo test --all-features`, 118 tests including `tests/sync.rs`): iroh-docs exercises the whole stack together. Gotcha when re-pinning a satellite: `cargo update -p iroh` alone can keep crates.io iroh (it kept 1.0.2) and report the patches as unused; `cargo update -p iroh --precise <version>` (or `cargo update -p iroh@<old> --precise <new>` when the lock holds two iroh versions), or temporarily requiring `iroh = "1.3.0"` and running `cargo update -p <crate>`, moves the transitive dependencies (restoring the original spec keeps the lock).

Aster validation after updating pins, from the Aster repository root:

```bash
cargo fmt --check
cargo clippy --manifest-path bindings/python/rust/Cargo.toml -- -D warnings
cargo test -p aster_transport_core
cargo test -p aster --all-features
uv run maturin develop -m bindings/python/rust/Cargo.toml
uv run pytest tests/python/ -v --timeout=30
```

Tag only after the Aster consumer trial passes against these exact commits (tags cannot be moved), then record the release:

```bash
git tag -a aster-iroh-v<published version> -m "Aster iroh v<published version>" <release commit>
git push origin aster-iroh-v<published version>
# re-pin only: git tag -a aster-iroh-v<current version>-p<n> -m "..." <re-pin commit>
```

Update this ledger on `main` (merge upstream `main` first) and the manifest in the Aster repository (`iroh-fork-manifest.toml`, the only copy). The manifest-update procedure that used to live here (edit `docs/aster-fork-manifest.toml` in this repository, commit it on the upgrade branch after the tag, copy it to the Aster repository) is retired. What the manifest update covers is unchanged: `wave`, `released`, every `[forks.*]` block (`upstream_base`, `tag`, `commit`, `branch`, `crate_version`), the `[transitive]` pins and the `[snippets]` `version_specs` / `patch_crates_io` (and `salvo_patch_crates_io`) blocks, with each `commit` equal to the rev the Aster repository pins (pin == tag == commit); check that it parses with `python3 -c "import tomllib; tomllib.load(open('iroh-fork-manifest.toml','rb'))"` (Python ≥ 3.11).

Local checkouts: downstream workspaces that use `[patch.crates-io]` path overrides into a local checkout (for example portal-sync) build whatever is checked out, not the pinned rev. After publishing, switch the local checkout to the released tag (the ledger is on `main`, not on the upgrade branch); check `git status --short --branch` and `git tag --points-at HEAD`; and run at least one path-override consumer check (for example `cargo check --locked -p portal-cas` in portal-sync).

Before the current branch model, fork `main` mirrored upstream `main` and was reset to it on each port (`git reset --hard upstream/main`, `git push origin main --force-with-lease`, the only place a forced push was allowed). Under the current model `main` is upstream `main` plus one commit (README preamble and this ledger), refreshed with `git merge upstream/main`, and is never reset or force-pushed.

## History

### 1.7.1002-p1: re-pin onto noq 1.7.1004 (2027-01-01), current

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.7.0` (`21eba9a79a`) | `aster-iroh-v1.7.1002-p1` | `1f965b7fefca4ae03bc07182653d50599cfc3b39` | `upgrade/iroh-v1.7.0` |

- **p1** (`1f965b7fef`): re-pin only, to noq 1.7.1004 (`cc9635298`, rows `bbr3-probe-rtt-app-limited` and `stream-window-growth`). Only the `[patch.crates-io]` noq revs and the lock change; no iroh source change. `cargo test --locked -p iroh --all-features --lib -- --test-threads=1`: 175 passed, 0 failed, 1 ignored. Consumer trial: Aster's CI passed on Linux, macOS and Windows with this commit. iroh-util, iroh-gossip, iroh-blobs and iroh-docs re-pin in the same wave.

### 1.7.1002 (2026-12-26), superseded by p1

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.7.0` (`21eba9a79a`) | `aster-iroh-v1.7.1002` | `c4173831ce45b1d0d15a9ce4d87108f3e7b69628` | `upgrade/iroh-v1.7.0` |

- Adds row 47 (`fix/refused-connection-log`). Noq stays at 1.7.1003. Consumer trial: Aster 0.4.0, whose release build passed in full on this commit.

### 1.7.1001-p2: re-pin onto noq 1.7.1003 (2026-12-15), superseded by 1.7.1002

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.7.0` (`21eba9a79a`) | `aster-iroh-v1.7.1001-p2` | `e0ee9db02fa8ba3e88f681d518df744612b2ebd4` | `upgrade/iroh-v1.7.0` |

- **p2** (`e0ee9db02f`): re-pin only, to noq 1.7.1003 (`71a6469cd`, rows `bbr3-renew-app-limited-marker` and `bbr3-ack-sampling`: BBRv3 renews the application-limited marker after an ACK and updates its model once per complete ACK sample). Only the `[patch.crates-io]` noq revs and the lock change; no iroh source change. `cargo test --locked -p iroh --all-features --lib -- --test-threads=1`: `cargo test --locked -p iroh --all-features --lib -- --test-threads=1`: 170 passed, 0 failed, 1 ignored. The satellites and Salvo re-pin in the same wave.

### 1.7.1001-p1: re-pin onto noq 1.7.1002 (2026-12-14), superseded by p2

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.7.0` (`21eba9a79a`) | `aster-iroh-v1.7.1001-p1` | `74f41d088a07ede8b352c0581ef85487c5ae933e` | `upgrade/iroh-v1.7.0` |

- **p1** (`74f41d088a`): re-pin only, to noq 1.7.1002 (`7f499557a`, row `retry-tag-backend`: the Retry integrity tag uses the linked crypto backend, so the lock no longer carries `aes-gcm` and its helper crates). Only the `[patch.crates-io]` noq revs and the lock change; no iroh source change. `cargo test --locked -p iroh --all-features --lib -- --test-threads=1`: 170 passed, 0 failed. The satellites and Salvo re-pin in the same wave.

### 1.7.1001 (2026-12-14)

Upstream v1.7.0 on Noq 1.7.1001 (`048b53eef`). Rows 33, 35 and 36 re-cut onto upstream's post-quantum defaults (see their rows); every other row replayed unchanged. `cargo test -p iroh --all-features --lib -- --test-threads=1`: 170 passed, 0 failed. Default features: iroh lib 162, iroh-relay all features 124, iroh-dns-server 29, iroh lib with only `tls-ring-ml-kem` 154, the `tls-ring` presets tests 2; all passed. Workspace Clippy with all features and the scoped fmt check are clean. The satellites re-pin (iroh-util `-p10`, iroh-gossip `-p8`, iroh-blobs `-p3`, iroh-docs `-p3`); Salvo 1.3.1001 rides the same Noq.

### 1.6.1002 (2026-12-10)

The post-quantum key exchange wave, on Noq 1.6.1002. Peers offer only `X25519MLKEM768`; relay, DNS, QAD, net report and pkarr clients offer it first and keep X25519 (rows 35 and 36, topic `feat/pq-key-exchange`). The 1.6.1001 X25519-only constraint is gone. Released in Aster v0.3.2568. The satellites re-pin (iroh-util `-p9`, iroh-gossip `-p7`, iroh-blobs `-p2`, iroh-docs `-p2`).

### 1.6.1001 (2026-12-05)

New upstream base on Noq 1.6.1001, with relay v3 and the home-relay and queue fixes. The AWS-LC rework (topic `fix/aws-lc-provider-v1.6.0`, `dfe187696a`) keeps upstream ACME and Hickory versions and adapts the provider call sites. The tagged build keeps its X25519-only key exchange policy pending the separate hybrid canary. Workspace Clippy passed and the all-features Iroh library suite passed 156 tests with one ignored on macOS 15.5.

### 1.5.1003-p1: re-pin onto noq 1.5.1003 (2026-12-03)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.5.0` (`ea3bbb6ab4`) | `aster-iroh-v1.5.1003-p1` | `e3d62a07059bf81fb7f276a9ad362a4eb1b8911c` | `upgrade/iroh-v1.5.0` |

- **p1** (`e3d62a07`): re-pin only, to noq 1.5.1003 (`c61de27d9`, row `fix/alpn-reject-close` — error-driven closes are transmitted, so a split-ClientHello ALPN rejection fails the dial fast). No iroh source change; iroh lib 142 passed, 0 failed. The satellites and Salvo re-pin in the same wave.

### 1.5.1003: defaults on aws-lc-rs (2026-12-03)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.5.0` (`ea3bbb6ab4`) | `aster-iroh-v1.5.1003` | `cedd2e0fb700b77ca26c3a1f249600ce7711636b` | `upgrade/iroh-v1.5.0` |

- Row 33 (`defaults-aws-lc`, `ceaa23c978`), then the release commit. The 2026-12-03 ring-removal wave (FIPS D4): iroh and iroh-relay default to `tls-aws-lc-rs`; the relay binary and its test helpers install the feature-selected `tls::default_provider()`; iroh-dns-server and iroh-bench get the same treatment. Requires noq 1.5.1002 (`1c5f80cf`, row 3 re-pin).
- Suites: iroh lib 142 passed, 0 failed, 1 ignored single-threaded; iroh-relay 102 passed with `--features server` (17 on defaults); iroh-dns-server 4 suites green. No source behaviour change beyond the crypto provider. **Consumer-trial caveat:** the tag is suite-qualified, not consumer-trial-qualified — portal-agent hits only its documented host-ffmpeg limitation at any pin, and the registry consumers trial after publication; the release-candidate pipeline on the next Aster release is the consumer gate.
- Satellites re-pinned to it (final lock-clean tags): iroh-util `-p6` (`c287ae35`), iroh-gossip 0.103.1001-p4 (`61ad7b18`), iroh-blobs 0.105.1001-p4 (`0d205eaa`), iroh-docs 0.101.1038-p3 (`6fd3b49e`).

### 1.5.1002: row relay-requirement (2026-11-24)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.5.0` (`ea3bbb6ab4`) | `aster-iroh-v1.5.1002` | `b0fac795ec2cabefbab48cf076f0ee32babf033e` | `upgrade/iroh-v1.5.0` |

- Same day as 1.5.1001, after consumers moved: row `relay-requirement` (`22c711d9c7`) makes iroh require iroh-relay 1.5.1002 instead of upstream's `^1.4.2`. Every member crate moves to 1.5.1002; noq stays 1.5.1001. No source change: `git diff b010df8a b0fac795` touches only `Cargo.toml` files and `Cargo.lock` (member versions).
- Checks: `cargo check -p iroh -p iroh-relay --all-targets --locked`; Aster's workspace `cargo check --all-targets --locked` on it; `publish-native-stack.py check` passes with the new sibling-requirement rule, which fails on 1.5.1001's metadata (iroh-relay ^1.4.2) and on no other fork crate (33 checked). Suites are 1.5.1001's: the code is identical.
- Satellites re-pinned to it (no version change, `-p` tags): iroh-util `-p3` (`489f339d`), iroh-gossip `-p1` (`c94c9f07`), iroh-blobs `-p1` (`da0a972e`), iroh-docs `-p1` (`716d8317`).

### 1.5.1001: iroh 1.5.0 on noq 1.5.1001 (2026-11-24)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.5.0` (`ea3bbb6ab4`) | `aster-iroh-v1.5.1001` | `b010df8a650f05f9bb309e021df8c44f09d6eb0b` | `upgrade/iroh-v1.5.0` |

- Full port onto `v1.5.0` in the 2026-11-24 fork-pin wave: nine patch commits and one release commit, every patch cherry-picked without conflict (the upstream range `v1.4.1..v1.5.0` touches only 4 lines near a patch, in `reportgen.rs`). Upstream changes in range: relay robustness, RUSTSEC-2026-0385 and -0386 lock bumps, netwatch and portmapper 0.20.2, noq 1.5.0, relay URL path prefix, `Connection` path wait helpers (#4672), stream affinity (#4654). Rows 30 (upstream #4600) and 44 (#4049) stay: both issues are still open upstream.
- Row 3: `[patch.crates-io]` names noq `819373fa` (1.5.1001) by git rev; lock refreshed with named `cargo update -p` only; `patch.unused` 0. All members and the noq requirements are at 1.5.1001.
- Suites: `cargo clippy --workspace --all-targets -- -D warnings` passes; `cargo test -p iroh --all-features --lib -- --test-threads=1` 148 passed, 0 failed, 1 ignored (the trial's figure). Patchbay on Linux (a runner host, 2026-11-24, on iroh's own lock with noq `819373fa`): iroh `tests/patchbay` 68 passed, 0 failed, 11 ignored (upstream's own "not yet passing" and "flaky" ignores), iroh-dns-server `tests/patchbay` 1 passed. Mixed-version smoke test (1.4 against 1.5 nodes): connect, Aster-framed RPC, blob fetch, gossip and docs sync all passed in both directions.
- Satellites re-pinned to it: iroh-util `-p2` (`e83da6f8`), iroh-gossip 0.103.1001, iroh-blobs 0.105.1001, iroh-docs 0.101.1037.

### 1.4.2003: row route-match-ignores-local and noq 1.4.1002 (2026-11-10)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.4.1` (`d6c6963b96`) | `aster-iroh-v1.4.2003` | `370b544341c076a738b8a888e51e012d6b438af5` | `upgrade/iroh-v1.4.1` |

- The "vpn-paths" wave. Row `route-match-ignores-local` (`456ceb374e`) is a code change, so it takes the next version under the fork version rule: 1.4.2003. Every crate in the workspace is bumped and requires noq 1.4.1002; `[patch.crates-io]` and `Cargo.lock` name noq `4e193fb2d` (tag `aster-noq-v1.4.1002`).
- Suites: iroh lib 144 passed (1 ignored); patchbay 67 passed (11 ignored), 0 failed.

### 1.4.2002: row 46 and noq 1.4.1001 (2026-10-28)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.4.1` (`d6c6963b96`) | `aster-iroh-v1.4.2002` | `9ba1447d2a3a12b6143fa0e345528686229b1a7c` | `upgrade/iroh-v1.4.1` |

- Row 46 (path selection by minimum RTT) is a code change, so it takes the next version under the fork version rule: 1.4.2002. Every crate in the workspace is bumped and requires noq 1.4.1001; `[patch.crates-io]` and `Cargo.lock` name noq `379f73677c` (tag `aster-noq-v1.4.1001`).
- `34ad5b111e` (noq 1.4.3, `de89867c9`) was the first commit for this release; it was superseded by `9ba1447d2a` before tagging, because noq's version moved from 1.4.3 to 1.4.1001 under the fork version rule (option E). Nothing at `34ad5b111e` was tagged or published.
- The satellites keep their caret requirements on iroh and noq; their own patch blocks are bookkeeping for standalone builds.

### 1.4.1 port and row 44 (2026-10-25)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.4.1` (`d6c6963b96`) | `aster-iroh-v1.4.2001` | `0739c259754353a455745273d4f7673e6d45570c` | `upgrade/iroh-v1.4.1` |
| `v1.4.1` (`d6c6963b96`) | `aster-iroh-v1.4.1` (superseded, never published) | `68b684ea3605fb48a4e09d026b51e1673a83d18d` | `upgrade/iroh-v1.4.1` |

- Row 44 (net report IPv6 grace) needed a new version. Upstream had released `v1.4.1` (the `rustls-webpki` 0.103.16 lock bump, test timeouts, changelog), so the fork was re-ported onto it; every row cherry-picked cleanly.
- It was first tagged `aster-iroh-v1.4.1` at version 1.4.1 under this ledger's old version rule, which collides with crates.io's upstream 1.4.1. `publish-native-stack.py check` caught it before anything was published; `0739c25975` bumps every workspace crate to 1.4.2001 (option E) and is the published commit.
- Satellites re-pinned to it: iroh-util `-p6`, iroh-gossip `-p6`, iroh-blobs `-p3`, iroh-docs `-p2` (`-p5`, `-p5`, `-p2`, `-p1` pinned the superseded 1.4.1 commit).
- Validation: (macOS, 2026-10-25) fmt and clippy `-D warnings` clean; `cargo test --locked -p iroh --all-features --lib -- --test-threads=1` 143 passed, 1 ignored; iroh integration tests passed. Aster consumer: fmt, workspace clippy, `aster_transport_core`, `aster --all-features`, `aster-expose` (edge) and `aster-transport-salvo` suites all passed against these pins.

### noq 1.4.1 and 1.4.2 re-pins (2026-10-22)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.4.0` (`55908a5809`) | `aster-iroh-v1.4.0-p2` | `91a92aa02bc2a06af613f3a708f84f51fe30d386` | `upgrade/iroh-v1.4.0` |
| `v1.4.0` (`55908a5809`) | `aster-iroh-v1.4.0-p1` | `41ec78b1034aad5cb7a2b88364955965092fa541` | `upgrade/iroh-v1.4.0` |

- No iroh source change; the crates stay 1.4.0 (noq requirement `^1.4.0` admits both) and are not republished. Row 3 only: `[patch.crates-io]` and `Cargo.lock`.
- **1.4.0-p1** (`41ec78b103`): noq 1.4.1 (`13dcb5b7`, `aster-noq-v1.4.1`: BBRv3 probe fixes and BBRv3 as the default controller, receive-buffer compaction, a non-zero pacing delay).
- **1.4.0-p2** (`91a92aa02b`): noq 1.4.2 (`a3c70b7a`, `aster-noq-v1.4.2`: incremental BBRv3 packet history, about 28 % fewer sender cycles per GiB under BBRv3). Validation: `cargo test --locked -p iroh --all-features --lib -- --test-threads=1` 142 passed, 1 ignored; clippy `--locked --workspace --all-targets --all-features -D warnings` and fmt clean.

### 1.4.0 wave (2026-10-21)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.4.0` (`55908a5809`) | `aster-iroh-v1.4.0` | `261ad623da7eb4dbdbdba2b7a20bcc178a1b7b7c` | `upgrade/iroh-v1.4.0` |

- Upstream released iroh `v1.4.0` (2026-10-20), which requires noq 1.4.0. The fork was re-ported onto it as `upgrade/iroh-v1.4.0`, on the Aster noq 1.4.0 fork (`535bd884`, tag `aster-noq-v1.4.0`). Published as 1.4.0, the upstream version, since Aster's registry has never served it; no release commit.
- Every row cherry-picked; upstream fixed neither #4600 (row 30) nor adopted a stable reset key (row 32). Upstream #4551 and #4605 merged cleanly beside rows 30 and 32. Row 3 is the patch block and lock only (`a95b697111`), since upstream already requires noq 1.4.0.
- Row 32's file list corrected: its own files are `iroh/src/socket.rs` and `iroh/src/tls/misc.rs`; `Cargo.toml`, `Cargo.lock` and `iroh/Cargo.toml` belonged to the 1.3.2 noq re-pin (row 3).
- Bridges unchanged: netwatch/portmapper stay at 0.19.3, `iroh-mdns-address-lookup` 0.4.0, `iroh-tickets` 1.0.0.
- Validation (macOS, 2026-10-21): fmt and clippy clean; iroh lib 142 passed (1 ignored), single-threaded. Aster consumer: `cargo check --workspace --all-targets` and preflight green; the full suites run in the release candidate.

### 1.3.0 wave (2026-10-03 onward)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.3.0` (`0072d7d84b`) | `aster-iroh-v1.3.2` | `a4a9a76b01bcfbad573dfc3186b014efa1c2532d` | `upgrade/iroh-v1.3.0` |

- Stack on `upgrade/iroh-v1.3.0`: `b5afe1aa30` (row 4), `5e92f80704` (gitignore), `52e3ef017c` (row 5), `6db27d8eeb` (fmt), `0a70368262` / `1974e95825` / `34136dc353` (row 3: noq 1.3.0, 1.3.1, 1.3.2), `fc873f0b45` (row 30), `32d0a63fff` (release 1.3.1), `ff98745bb6` (row 32), `a4a9a76b01` (release 1.3.2).

- Upstream released iroh `v1.3.0`, which bumps to noq 1.3.0, net-tools 0.19.3, a stable `ed25519-dalek` 3.0.0 within `>=3.0.0-rc.0,<4.0.0`, and replaces hickory with `n0-dns-resolver` 0.1. The fork was re-ported onto `v1.3.0` (`0072d7d84b`) as `upgrade/iroh-v1.3.0`, validated, tagged `aster-iroh-v1.3.0` and pushed to Forgejo. Fork `main` was fast-forwarded to upstream `main` (`b4c8fc68ef`, no force) and the upstream `v1.3.0` tag was mirrored to Forgejo.
- **Row 5 conflict** in `iroh/src/socket/transports.rs`: upstream renamed the macro argument to `$transport` (`debug!(transport = %$transport, …)`). The throttle was re-expressed at upstream's `debug!` level with that field; upstream's new `#[cfg(test)] mod tests` was kept beside `recv_error_log_tests`; and upstream's `custom_only_transports` test helper (a literal `Transports {..}`) gained `recv_error_count: 0` in the same commit. The commit message records the resolution and the full `-x` provenance chain (`022676dabb` → `4114c449c5`).
- **Cargo.toml:** upstream appended `[workspace.metadata.cargo-semver-checks.lints]` where the old patch block lived; both kept. `Cargo.lock` regenerated with `cargo update -p noq -p noq-proto -p noq-udp`, resolving all three from `git+https://forge.emrul.dev/Aster/noq.git?rev=67c1364…`.
- **Upstream security fix now included:** `2b9f441801` (GHSA merge, first in iroh 1.1.0): the relay path drops oversized datagram segments and keeps processing batches after an empty one. It arrived with the rebase; nothing to carry.
- **RUSTSEC-2026-0285 (rustls):** upstream `78f66a22cb` bumped rustls in iroh's `Cargo.lock` (now 0.23.45; 1.0.1 locked 0.23.41). The manifest requirement stays `rustls = "0.23.33"`, so downstream lockfiles do not inherit the fix: the Aster repository (and any other root) must `cargo update -p rustls` to a patched release.
- `n0-dns-resolver` 0.1.0 is new and needs no registry bridge; `netwatch`/`portmapper` moved to 0.19.3 (net-tools `0030e57fc70981895bb86212ff0f059cc41c8a4e`), and the netwatch bridge was republished at 0.19.3 because it depends on `noq-udp`.
- Validation (macOS, rust 1.96; patchbay tests not run): `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy -p iroh --all-features --tests -- -D warnings` clean; `cargo test -p iroh --all-features --lib -- --test-threads=1` 130 passed / 1 ignored; `recv_error_log_tests` 1 passed; `--test integration` 1 passed.
- **Same day: `aster-iroh-v1.3.0-p1`** (`1974e958`) only re-pins noq to 1.3.1 (the noq `read_to_end` fix for upstream #794), so iroh stays 1.3.0; its `noq = "1.3.0"` requirement admits 1.3.1. Validation: clippy and lib tests 124 single-threaded. The satellites' own patch blocks moved to iroh `1974e958`.
- **1.3.1** (`32d0a63fff`, tag `aster-iroh-v1.3.1`): row 30.
- **1.3.2** (`a4a9a76b01`, tag `aster-iroh-v1.3.2`): row 32 plus the noq 1.3.2 re-pin. iroh-docs 0.101.5-p2 (2026-10-16), iroh-gossip 0.101.1-p1 and iroh-util 0.6.3-p1 (2026-10-18) re-pinned their own patch blocks to iroh `a4a9a76b`.

### 1.0.1 wave (2026-07-02)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.0.1` | `aster-iroh-v1.0.1-p1` | `b15ae8071384f2643b46600ccfebbc2f4d36b6e9` | `upgrade/iroh-v1.0.1` |

- Upstream `v1.0.1` bumped to noq 1.0.1 and net-tools 0.19.1. noq 1.0.1 absorbed the Windows UDP root-cause fix; the recv-error log throttle (row 5) was not absorbed and stayed.
- Carried: the noq fork `[patch.crates-io]` entries (pinned to noq `c84091f4c`), the `poll_driver` re-export, the gitignore, the recv-error throttle (cherry-picked clean from `fix/windows-busy-loop` `022676dabb`), and lockfile and fmt fixups.
- On 2026-08-13 the iroh-family forks' own `[patch.crates-io]` blocks, which had named the GitHub mirror at the 1.0.0-wave iroh (`3c329f0c`) and noq (`ddb8829d`), were swept to Forgejo at this wave's revisions (`-p1` tags), in dependency order noq → iroh → iroh-blobs → iroh-docs / iroh-gossip. Aster's product graph was never affected (its root patch overrides them), but each fork's own build and tests had compiled a stack Aster does not ship. No `src` change, no crate version change, nothing republished.
- The Aster repository bumped `iroh = "=1.0.1"` alongside the rev pins; `cargo update` pulled transitive `netwatch`/`portmapper` 0.19.1 and `netdev` 0.45.
- Validation: fmt, clippy (`-D warnings`, `--all-features --tests`), iroh 142 tests single-threaded; downstream `aster_transport_core` (242) and `aster --all-features` (94), PyO3 clippy clean, `maturin develop` and 1117 Python tests.
- The branch tip `4b7e53fb8b` holds the full 1.0.1-wave docs history. Local checkout at the end of the cycle: `upgrade/iroh-v1.0.1` (the ledger commit is one past the tag).

### Windows UDP busy-loop fix (2026-07-01)

- The Aster/iroh endpoint busy-looped on Windows (~120% CPU plus a log flood of `recv error … os error 10054`) when a peer or candidate became unreachable mid-session. The root cause was in noq (fixed there, later absorbed upstream in noq 1.0.1). This repository carried the defence-in-depth log throttle (row 5) on `fix/windows-busy-loop`, based on the upstream tag `v1.0.0`: `022676dabb`, cherry-picked `-x` onto the live upgrade branch as `f0d154aca9`. A root-cause write-up and deterministic repro were kept by Aster outside the fork.
- Validation on macOS: `cargo test -p iroh --lib recv_error_log_tests`, clippy and fmt clean.

### 1.0 wave (2026-06-21)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `v1.0.0` | `aster-iroh-v1.0.0` | `3c329f0c350b98a772bccdf697bfcc519fcdf25a` | `upgrade/iroh-v1.0.0` |

- Coordinated upstream 1.0 wave. The patch stack was carried forward unchanged from rc.1 and cherry-picked clean. Forced transitive bumps from upstream's `feat!: update to 1.0 dependencies`: `ed25519-dalek` `=3.0.0-pre.7` → `=3.0.0-rc.0`, `iroh-mdns-address-lookup` 0.3 → 0.4. No Aster core API changes were needed (already on rc.1).
- Every tag pointed at exactly the commit Aster pinned (no docs-only `-pN` retags this cycle); the ledger commit sat on the branch after the tag, so the local checkout had to stay on `upgrade/iroh-v1.0.0` to see the ledger.
- Validation: per-fork fmt/clippy/tests, then `aster_transport_core` (229) and `aster` (68) Rust tests and `maturin develop` + 1117 Python tests.

### rc.1 port (2026-06-07)

- Before the port Aster pinned `77a68a5477` (tag `aster-iroh-v1.0.0-rc.0`), upstream base `v1.0.0-rc.0` (`96b4b0e80d`), branch `upgrade/iroh-v1.0.0-rc.0`; stack range `v1.0.0-rc.0..aster-iroh-v1.0.0-rc.0`. Target `v1.0.0-rc.1` (`ee8b6a3d93`).
- Ported and published: fork `main` mirrored upstream `main` (`ee8b6a3d93`); branch `upgrade/iroh-v1.0.0-rc.1` and tags `aster-iroh-v1.0.0-rc.1` and `aster-iroh-v1.0.0-rc.1-p1` pushed to `aster-rpc/iroh`, based on `v1.0.0-rc.1`. The `-p1` tag was docs-only relative to the code tag and was the preferred local checkout for reading the ledger.

| Commit | Purpose |
|---:|---|
| `00e016455d` | Cherry-pick of `7793d702a5`: Aster noq `[patch.crates-io]` entries. |
| `e1be58459e` | Cherry-pick of `a6c4e1a2fc`: re-export `noq::poll_driver` as `iroh::poll_driver`. |
| `5aa2363baf` | Pin the noq patches to rev `e968659c47057b18210a4a03dc2366c65fe8f654` instead of `branch = "main"`, because fork `main` now mirrored upstream. |
| `8a751a69f7` | `cargo fmt` after the rc1 port. |
| `06bd1f5a90` | `Cargo.lock` resolves `noq`, `noq-proto` and `noq-udp` from the Aster rc1 noq fork rev. |
| `62a6fe93de` | Cherry-pick of `a4efd34a28`: ignore local `docs/aster/` notes. |
| `ae6c474ee5` | Recorded the satellite rc1 ports and the iroh-docs content-ready patch in the ledger. |

- Validation: `cargo fmt --check`; `cargo test -p iroh --all-features -- --test-threads=1` (the threaded run hit the SIGSEGV noted under Porting).
- The rc.1 command sequence was `git cherry-pick -x 7793d702a5 a6c4e1a2fc` (optionally `a4efd34a28 77a68a5477`) onto `upgrade/iroh-v1.0.0-rc.1`, then tag `aster-iroh-v1.0.0-rc.1`. The Aster root patch block then pointed `iroh`, `iroh-base` and `iroh-relay` at `https://github.com/aster-rpc/iroh`; it now points at the Forgejo repository.
- Local checkout at the end of the cycle: `aster-iroh-v1.0.0-rc.1-p1`.
