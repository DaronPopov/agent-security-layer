# Performance

The final production address-space benchmark used the stock 512 MiB, two-CPU and 128-PID profile, with a 32 MiB address-space cap per ASL worker. Warm iterations started a supervisor inside the existing container and offered 12 condition-evaluation jobs. The mixed lane replaced one input with a malformed request and verified 11 results. The sequential control directly invoked the same packaged worker serially. Cold runs measured Docker launch through receipt of one verified result. Warm lanes had two warmups and ten observations. Cold had one warmup and five observations.

| Lane | Samples | Median / p95 / max, ms | Successful jobs/s | Aggregate cgroup peak, bytes |
| --- | ---: | ---: | ---: | ---: |
| Sequential | 10 | 86.963 / 87.597 / 87.884 | 138.1 | 9,080,832 |
| One slot | 10 | 88.166 / 88.859 / 88.866 | 136.1 | 8,658,944 |
| Two slots | 10 | 48.537 / 49.101 / 49.179 | 247.4 | 12,767,232 |
| Four slots | 10 | 47.840 / 70.035 / 70.084 | 248.6 | 19,554,304 |
| Eight slots | 10 | 49.302 / 81.533 / 83.871 | 241.6 | 23,736,320 |
| Mixed, four slots | 10 | 30.333 / 68.432 / 68.594 | 253.9 | 18,554,880 |
| Cold | 5 | 127.535 / 131.456 / 131.755 | 7.8 | Unavailable |

The p95 uses linear interpolation and throughput uses total verified good jobs over total measured time. The aggregate cgroup counter includes supervisor, helpers and charged pages. Individual ASL worker and supervisor RSS, locked memory and creation, configuration and cleanup timing were unavailable in this benchmark. CLI lock and latency data use separate workloads. Delegated performance and the cost of additional isolation remain unresolved. [Raw benchmark rows](evidence/address-space-bench.tsv) · [CLI measurements](memlock-qualification.md)
