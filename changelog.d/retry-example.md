kind: README example: retry when a save is refused as changed
---
The README now shows a small retry loop for a service that writes: on `StoreError::Changed`, open the store again and repeat the change. The example runs as a doctest.
