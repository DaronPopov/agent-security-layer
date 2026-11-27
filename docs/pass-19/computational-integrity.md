# Computational integrity

All five protected process identities, start times and scope assignments persisted through 33 trials. Their external limits read back unchanged at each boundary. Across 165 workload trial records, the code checked 28,576,375 timed operations, including 819,297,888 individual state transitions checked in groups of 32. No oracle mismatch, unexpected exit, protected OOM or deadline miss was observed. Active-lane progress was measured independently of ASL's output and status.

Separate scope owners remained responsible for process teardown. ASL worker reaping and cleanup ran during protected computation, including mixed failure, cancellation and the host worker-local OOM fixture. The Docker collision control independently checked that the pre-existing fixture still had the exact container ID and running state after ASL returned 76. The fixture owner removed it after verification. No broad cleanup was used in the new harness.

These results cover bounded synthetic operations on this host. They cannot exclude every brief scheduler interruption, and they do not establish correctness for untested applications or live mutations. [Per-trial evidence](evidence/coexistence.jsonl) · [Failure containment](failure-containment.md)
