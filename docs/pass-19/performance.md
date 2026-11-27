# ASL performance alongside protected computation

The stock shipping image ran the same condition-evaluation input independently and beside the protected set. The unchanged aggregate envelope was 512 MiB, two CPUs, 128 PIDs and zero swap, with a 32 MiB address-space limit per worker. Each warm invocation offered twelve requests. The mixed lane expected eleven verified results and one item failure. The sequential lane invoked packaged workers serially. Other lanes used the production coordinator. Results include local Docker exec transport and result collection. The rate divides verified jobs by the sum of timed invocation durations.

| ASL lane | Standalone / concurrent good jobs/s | Standalone median / p95 / p99, ms | Concurrent median / p95 / p99, ms | Concurrent ASL cgroup peak, bytes |
| --- | ---: | ---: | ---: | ---: |
| Sequential | 117.4 / 96.6 | 100.7 / 109.3 / 111.6 | 132.7 / 137.5 / 139.3 | 12,140,544 |
| Two slots | 152.0 / 117.9 | 78.4 / 82.9 / 86.1 | 105.0 / 108.8 / 110.8 | 14,835,712 |
| Four slots | 197.1 / 138.4 | 57.8 / 74.6 / 80.3 | 86.7 / 93.8 / 95.5 | 18,489,344 |
| Eight slots | 202.8 / 132.1 | 53.0 / 88.6 / 91.6 | 96.9 / 99.7 / 100.9 | 24,891,392 |
| Mixed, four slots | 175.7 / 128.5 | 58.4 / 80.5 / 85.8 | 84.6 / 93.2 / 93.9 | 16,904,192 |

Concurrent four-slot execution delivered more ASL jobs per second than eight slots in this run and left more capacity for the protected stateful workload. Cancellation returned 143 with no result stream on 129 bounded invocations. Its median was 87.0 ms and p99 was 92.0 ms including the fixed signal delay and Docker exec transport. No timing for the delegated runtime or parallel CLI memlock is available. [Independent ASL samples](evidence/asl-only.jsonl) · [Concurrent samples](evidence/coexistence.jsonl)
