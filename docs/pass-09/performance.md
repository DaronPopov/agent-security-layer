# Performance

Ten repetitions per command and lane on the same Linux 7.0.0-38 x86-64 runner. Each cell shows median and minimum–maximum in microseconds. Direct timing includes process launch through no-new-privileges and startup to failure, measured separately with tracing disabled. The ASL interval covers admission, helper, native startup to failure and capture/reap. Driver timing includes privilege checks and initial limit observation. Wrapper residual is paired per trial, computed as Bash launch-window wall time minus driver interval. It includes shell provisioning, timeout and setpriv launches, driver startup, and result writing/reap. It excludes the overall run's one-time setup and diagnostic probes.

| Command | Direct launch | ASL interval | Bash trial wall | Wrapper residual |
|---|---:|---:|---:|---:|
| Version | 3,383 (3,197–4,284) | 3,604 (3,430–4,040) | 8,124 (7,749–8,488) | 4,407 (4,279–4,662) |
| Builder | 2,822 (2,688–2,996) | 3,305 (3,105–3,460) | 7,814 (7,525–8,321) | 4,464 (4,343–4,837) |
| Known | 3,849 (3,387–4,170) | 3,770 (3,427–3,809) | 8,248 (7,707–8,908) | 4,439 (4,242–5,076) |
| Malformed | 3,435 (3,254–4,368) | 3,721 (3,405–5,280) | 8,282 (7,951–10,211) | 4,506 (4,405–4,993) |

A rerun of the existing PASS 08 optimized scratch benchmark measured 115 ns per in-process preflight, and 0.701 ms for preflight, helper, trivial target exec and reap. Its seven batches had 200,000 and 100 iterations respectively. PASS 08 reported 115 ns and 0.708 ms. PASS 08 direct warm version failure was 2.81 ms median. The PASS 09 direct lane includes setpriv and uses a different batch size and timing window. These comparisons do not isolate an incremental native startup cost.

The driver ELF was 562,920 bytes and the helper ELF 487,256 bytes. The operator CLI was 7,020,584 bytes and the builder 5,093,720 bytes. GNU time measured separate peak RSS of 12,612 KiB for version, 11,156 KiB for builder help, 12,652 KiB for known inspection and 12,404 KiB for malformed inspection. These processes exited before dispatch. [Timing data](evidence/) · [Residency](memory-residency.md)
