kind: deliver plan, apply and verify name the target on every line
---
Each line of `secretant deliver plan`, `apply` and `verify` now reads `NAME word: TARGET` (an environment file's target ends with its variable in brackets), so placements of one secret in several files can be told apart; before, only blocked and failed lines named the target. A line still starts with the name and the word. No value is ever in a line (the canary test covers plan, apply and verify). README and UPGRADING say so.
