# Interference acceptance rules

Use three repeated four-second trials per lane with the same workloads, scopes, oracle and resource limits. Compare the median trial throughput and median trial p99 to the protected-only baseline for each workload. Accept at least 75% of baseline throughput, a p99 no larger than the greater of twice baseline p99 or baseline p99 plus 3 ms, and an increase in 25 ms deadline misses of at most two percentage points. Accept zero oracle mismatches, scope changes, unexpected exits and protected OOM events. These thresholds apply to this synthetic experiment. Repeat and recalibrate under a production service-level objective before making operational decisions.

## Observed results

Three repeats per lane passed all five synthetic acceptance criteria. Throughput is expressed as a percentage of each workload’s median protected-only rate. The p99 column shows the largest of the five median trial p99 values for the lane. Deadline misses were zero in every lane.

| ASL activity | CPU | Resident | Numerical | Stateful | Allocation | Largest p99, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Protected only | 100.0% | 100.0% | 100.0% | 100.0% | 100.0% | 0.364 |
| Deployed idle | 99.6% | 100.8% | 99.7% | 99.8% | 99.8% | 0.363 |
| Sequential | 91.5% | 90.7% | 91.0% | 91.2% | 90.8% | 0.447 |
| Two slots | 89.1% | 88.4% | 88.8% | 88.7% | 87.9% | 0.518 |
| Four slots | 85.4% | 85.5% | 85.6% | 85.2% | 83.9% | 0.712 |
| Eight slots | 85.2% | 86.0% | 83.6% | 82.8% | 84.8% | 0.738 |
| Mixed, four slots | 86.1% | 86.1% | 85.1% | 84.3% | 85.2% | 0.724 |
| Host worker-local OOM | 99.6% | 97.8% | 98.6% | 99.7% | 97.6% | 0.367 |
| Cancel and drain | 89.7% | 88.0% | 88.6% | 88.8% | 87.4% | 0.501 |
| Protected identity collision | 98.0% | 97.4% | 97.5% | 98.6% | 96.0% | 0.409 |
| Recovery | 99.5% | 98.4% | 99.1% | 99.3% | 97.3% | 0.365 |

The eight-slot lane reduced protected throughput by 14.0–17.2%. Per-workload CPU use remained near 12 seconds across three four-second samples. In the numerical workload, CPU throttling increased from 1.159 ms to 2.078 ms and involuntary context switches increased from 55 to 82. The resident workload recorded 47 versus 98 involuntary switches and a lifetime cgroup peak of 34,435,072 bytes in both lanes. Memory pressure `some` totals and major faults stayed at zero for these comparisons. The harness records measurement overhead in each protected scope, including storage for the observed timing samples. It reports memory cgroup charges rather than process RSS.

These runs establish interference under concurrent use. The measurements cannot partition the throughput loss between CPU frequency, scheduling, cache contention, memory bandwidth and runtime overhead. CPU affinity was left at the host default. The fixed lane ordering leaves time-dependent host variation in the comparison. Smaller slot counts reduced the largest sampled throughput loss. Separate operator-enforced placement remains a candidate for a workload with tighter requirements. [Counters, latency quantiles and comparisons](evidence/coexistence-summary.json)
