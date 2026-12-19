kind: Added
---
Updated configurant, serde_json and rmcp to their latest versions. The `secretant cloudflare` command can now be tested end to end against a fake API on this machine through a test-only feature, `test-base-url`: it is off by default, is not part of any install line, and accepts only an `http` address on localhost, so the API token cannot be sent anywhere else. New tests for the redacted debug text of the read handles and for the prompt's refusal without a terminal; mutation record extended to `read`, `value`, `prompt` and the installer files.
