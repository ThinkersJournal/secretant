---
kind: fixed
---
Doc comments and `--help` text describe what `deliver`, the Cloudflare send, the place plan, import and `delete`
do. New tests in `tests/rustdoc_claims.rs`.

A ledger write that fails now leaves the loaded `Ledger` as it was. The messages for a target or ledger that
cannot be read or written, and for a plan that no longer holds, now say which.

In 0.1.5 through 0.3.13 the docs said that a failed placement or Cloudflare send leaves the target or every secret as it was; that was incorrect when the ledger could not be written after the write, because the new value is then already in place, or when Cloudflare did not confirm a request it had received.

In 0.1.5 through 0.3.13 the docs of `cf::apply` and `cf::verify` spoke of a secret older than the store's latest version; that was incorrect; they now say the version last sent is not the store's latest.

In 0.1.5 through 0.3.13 the docs of `State::Drifted` said the target holds no version the ledger placed; that was incorrect; they now say it holds neither the latest value nor the version the ledger last placed there.

In 0.1.5 through 0.3.13 the docs of the place plan said a changed target or store refuses it; that was incorrect; they now say a changed placement state refuses it.

In 0.3.9 through 0.3.13 the docs of `apply_import` and `ImportReport::added` said added names come with all their versions; that was incorrect; they now say a name deleted here comes back as one new version.

In 0.3.9 through 0.3.13 the `delete` help said "a person only"; that was incorrect; it now says the name is typed back or given with `--confirm`.

In 0.1.5 through 0.3.13 the docs said the installer's Secrets step asks for the secrets; that was incorrect; they now say it stores what the caller gives or asks to have generated.

In 0.1.5 through 0.3.13 the docs said that `plan` and `plan_place` read nothing; that was incorrect; they now say they write nothing, and `plan_place` that it reads the store and the targets.

In 0.1.5 through 0.3.13 the docs of `SecretRequest::rotate` named `false` as its default; that was incorrect, the field has none; they now say `false` keeps an existing name.

In 0.2.1 through 0.3.13 the docs called the OS-bound wrap Windows only; that was incorrect, macOS and Linux have it with the `os-keystore` feature; they now point to `FileStore::add_os_wrap`.
