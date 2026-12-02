# Survey results

Raw `results.jsn` files from the x87 survey runner (https://x87survey.org, source https://github.com/robertothais/x87-survey), one per CPU, uploaded to the survey on 2026-11-30 and 2026-12-01. Each file records the runner version, the softfpu version it compares against, the CPU identity and the first 256 mismatches. The files name no host.

| File | CPU | Runner build | Runner | softfpu | Minutes | Mismatches stored | SHA-256 (first 16) |
|---|---|---|---|---|---|---|---|
| `amd-k8-turion-tl66.jsn` | AMD Turion 64 X2 TL-66 (K8), bare metal | linux-x86_64 | 0.1.4 | 0.2.3 | 10.2 | 256 | c33446deebe7c61a |
| `amd-zen1-epyc-7551-a.jsn` | AMD EPYC 7551 (Zen 1), cloud VM | linux-x86_64 | 0.1.4 | 0.2.3 | 10.2 | 256 | 8639b10222e2142e |
| `amd-zen1-epyc-7551-b.jsn` | AMD EPYC 7551 (Zen 1), cloud VM | linux-x86_64 | 0.1.4 | 0.2.3 | 10.2 | 256 | 5d9aa47234b20068 |
| `amd-zen3-epyc-7763.jsn` | AMD EPYC 7763 (Zen 3), cloud VM | linux-x86_64 | 0.1.4 | 0.2.3 | 10.2 | 256 | b151232f3c565240 |
| `amd-zen3-ryzen5-5600x3d.jsn` | AMD Ryzen 5 5600X3D (Zen 3), bare metal | linux-x86_64 | 0.1.4 | 0.2.3 | 242.4 | 256 | 4bc2db46e1967ec4 |
| `amd-zen4-ryzen9-7945hx-wsl2.jsn` | AMD Ryzen 9 7945HX (Zen 4), WSL2 guest | linux-x86_64 | 0.1.4 | 0.2.3 | 10.2 | 256 | d884a6978fbc79b2 |
| `intel-broadwell-ep-xeon-2.20ghz-linux.jsn` | Intel Xeon @ 2.20 GHz (CPUID family 6, model 79: Broadwell-EP), cloud VM | linux-x86_64 | 0.1.4 | 0.2.3 | 335.4 | 0 | 819eab87fb9b0fd0 |
| `intel-broadwell-ep-xeon-2.20ghz-freebsd.jsn` | same CPU model, cloud VM, FreeBSD 15.1 | freebsd-x86_64 | 0.1.5 | 0.2.3 | 15.0 | 0 | 3be9c071457c9350 |

Reading the table:

- The survey counter on the site read 14 reports after these uploads; seven were uploaded in this work and the Ryzen 5 5600X3D file was uploaded by the owner earlier.
- A VM runs x87 instructions on the physical core, so the arithmetic results are silicon results; the site asks for physical hardware only, and the owner chose to submit the cloud runs.
- The Linux binary is the author's unmodified release (sha256 `5b4ef165c596c71803ba4b5f2e3f7ed250b0e8d60981db11374563a2493c61a9`). The FreeBSD binary is the same author's v0.1.5 source, unmodified, cross-compiled against that host's system libraries.
- 256 is the number of mismatches the file stores, not a rate. On every AMD file the mismatches fall in the transcendentals, where the library follows Intel.
- The CPU model name "Broadwell-EP" comes from the CPUID model number (79) and not from the cloud provider.
- No bare-metal Intel part took part. That gap is open item O1 in `.agents/tasks.jsonl`.
