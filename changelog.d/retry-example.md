kind: Docs: retry example, writers and delete decisions, upgrade notes
---
The README shows a bounded retry on `StoreError::Changed` that runs as a doctest. `docs/DESIGN.md` records how several programs share a store file and that v1 has no delete. `UPGRADING.md` lists what changes from 0.2.6 to 0.2.18. Docs only; no behaviour change.
