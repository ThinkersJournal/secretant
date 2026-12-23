kind: Fixed
---
`restore`, `restore-test` and `doctor` read each kept version of an entry, also when the first kept version is above 1 because the name was deleted and stored again. `tests/delete.rs` runs the backup, restore and doctor readers after delete, repeated delete, delete of every entry, a later put, restore, export and import, and checks each time that a changed byte is refused.
