# Claims register

Each claim has an evidence class, its source in this repository, a falsifier and a status. Classes: **hardware** (instruction results read from silicon), **runtime** (a program run on one host), **build** (compiles, tests, lints), **manual** (a statement from a published manual), **inference**. A claim's scope is the hosts and operands named.

| ID | Claim | Class | Source | Falsifier | Status |
|---|---|---|---|---|---|
| CL-01 | softfpu matches Intel x87 results on every operand tested (0 mismatches). | hardware | `doc/survey-results/intel-*` (3.3 billion cases Linux, 15 minutes FreeBSD); `doc/hardware-results/intel-xeon-2.20ghz.txt` | One Intel part where `x87-diff check` or the survey reports a mismatch | holds on one core generation (Broadwell-EP, cloud VM) |
| CL-02 | AMD K8, Zen 1, Zen 3 and Zen 4 return identical transcendental results to each other on the sampled operands, and differ from the library. | hardware | `doc/hardware-results/amd-*.txt`, `doc/survey-results/amd-*` | Two AMD files with different digests on the same operands | holds on the sampled operands (4,000 pairs per configuration) |
| CL-03 | FSCALE by an exact zero count with UE unmasked differs between Intel and AMD. | hardware | `tools/x87-diff/README.md` (Vendor splits) | An AMD part that leaves ST(0) unchanged, or an Intel part that raises UE | upstream confirmed on a second Intel core and fixed it in 0.2.4 |
| CL-04 | The harness fails when a kernel or its own model carries a fault. | runtime | `tools/x87-diff/README.md` (Calibration) | A listed fault that leaves exit status 0 | twelve faults run, eight recorded |
| CL-05 | Linux maps each unmasked exception to the expected SIGFPE `si_code`, and x87 state survives context switches and a signal handler. | runtime | `doc/hardware-results/kernel-amd-zen3-ryzen-5600x3d.txt` | A host where `x87-diff kernel` fails | holds on one Zen 3 host; an Intel run was observed and not retained |
| CL-06 | The kernel-mode view (CR0 NE=1, EM=0, TS=0; XCR0 0x207; XSAVE 2440 bytes; FCW 0x037f) holds in a KVM guest. | runtime | `tools/x87-kmod/guest-log-linux-7.3.5.txt` | A guest with another value under the same kernel | holds in one guest; a guest's control registers are the hypervisor's |
| CL-07 | Zen 3 FADD, FMUL, FDIV, FRNDINT, FXAM and FCOM cycle counts equal or sit within about 0.5 cycles of Agner Fog's figures. | runtime | `tools/x87-diff/README.md` (Dependent chains) | A rerun outside the stated spread | operands fixed at normal values and 64-bit precision |
| CL-08 | The load-and-pop cycle table is a lower bound for pipelined instructions. | runtime | `tools/x87-diff/README.md` (Core cycles) | A dependent-chain run of FSCALE or FSQRT below the table | holds; chains for those two instructions are not built |
| CL-09 | The seven constant loads follow the table in `extended::constant` for all four rounding controls. | hardware, inference | `src/x86/extended.rs`; read from a Zen 3 core; recomputed with exact arithmetic; matched to public emulator tables | A host returning a different 64-bit significand | holds; no Intel run of the loads |
| CL-10 | FXAM classes and condition codes follow `extended::classify`, including unnormals and pseudo-zero. | hardware | `src/x86/tests.rs` | An encoding whose FXAM codes differ | holds on a Zen 3 core |
| CL-11 | The 8087 and 80287 differ from 387-class behavior in the ways `doc/8087-differences.md` lists. | manual | `doc/8087-differences.md` (1987 80287 manual) | A measurement on 8087 or 80287 silicon | unmeasured on silicon |
| CL-12 | The library's tests pass on aarch64 and i686, and its TestFloat comparison passes. | build | CI | A failing CI job | holds at the current main |
| CL-13 | Upstream declined the harness, the kernel probe and the API additions. | record | upstream issue 2, closed pull request 3 | none | final; withdrawn pull requests 4 and 5 |

## Open claims

| ID | Question | Cheapest decisive test |
|---|---|---|
| O1 | Does the library match bare-metal Intel parts of other generations? | Run `x87-linux64` (or `x87-diff check`) on a physical Intel PC and compare digests |
| O2 | Do #NM on CR0.TS and the XSAVE image behave as documented? | A kernel module that writes CR0.TS behind its own arming token, in a throwaway guest |
| O3 | Do FSCALE and FSQRT show their latency in a dependent chain? | Extend `x87-diff chain` to those two |
| O4 | Do the cloud CPU models differ in transcendental bits among Intel generations? | Free-tier notebooks or VMs on different Intel generations |
