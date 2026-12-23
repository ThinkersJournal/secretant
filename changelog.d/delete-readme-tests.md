kind: README for delete, backups and bundles; mutation record for delete
---
The README says what `secretant delete` leaves behind and how `restore`, `export` and `import` are called, each checked by a reader who had only the README and then by a run. The refusal sentences of `delete` are asserted by text, `FileStore::drop_previous` reports a `.prev` that cannot be removed (tested, and the mutant is now caught), and `docs/MUTATION-RECORD.md` lists the delete and changed functions by name.
