# Agent-facing utility

| Capability | Useful action | Exposure boundary |
|---|---|---|
| Keepalive quote check | Analyze recorded rows, distinguish a malformed row from a body mismatch, correlate accepted rows to exact recorded bytes if a trusted caller supplies the expectation. | A bounded read-only operation. Treat native output and all evidence bytes as untrusted at ingestion. Assign identity and freshness only from independent relying-party inputs. |
| Artifact inspection | Observe the structure and apparent backend of candidate artifacts and compare metadata for a human review. | Candidate after CLI qualification. Use isolated bounded input snapshot, a fixed read-only command and a known executable. Parsed metadata and even an asserted digest carry no authentication guarantee. |
| Version and command list | Check compatibility and retain diagnostic context. | Internal context. Build identity needs provenance in addition to native version output. |
| Host status, lists and preflight | Observe configured and measured state for troubleshooting. | Later target observer role with scoped snapshots. Access failures and stale observations matter. Avoid requiring target credentials for agent authoring. |
| Compilation, manifest and package transformation | Produce candidate intermediates after constraints have been checked. | Separate validated authoring lane. Constrain execution and keep build signing and package publishing in operator custody. |
| Full attestation | Verify a scoped relying-party claim against a trusted challenge and identity policy. | Deferred pending real fixture and expectation contract. Keep collection and activation at the target. |
| Signing, publication, activation and enforcement | Make durable or privileged changes. | Independent operator/target authority only. An agent may describe intent or analyze results. |

A constrained future language could express observation, structural validation and evidence analysis when these contracts are available. Current empirical evidence is sufficient for a narrow offline quote/body analysis slice. It is insufficient to qualify the wider authoring-to-enforcement language objective. The blocked inspection case is an integration environment finding. It gives no evidence that a native parser abstraction should replace Shirudo.
