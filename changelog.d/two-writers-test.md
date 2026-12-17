kind: Test pins what two open writers do to one store file
---
`tests/two_writers.rs` shows that two handles open on one store file overwrite each other (the last save wins, with no error), and that reopening before each write keeps both entries. No behaviour change; it states the limit for a service and the command line sharing a store.
