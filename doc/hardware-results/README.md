# Hardware results

Raw output of `x87-diff check 4000` (see `tools/x87-diff`) on six x86-64 hosts, run
on 2026-11-30 with the same operand seed, so equal `digest` values on two files
mean equal hardware results on the same operands. The host's CPU is the file name.

| File | CPU | Result |
|---|---|---|
| `intel-xeon-2.20ghz.txt` | Intel Xeon, 2.20 GHz (cloud VM) | harness exit 0; every configuration matches the library |
| `amd-k8-turion-tl66.txt` | AMD Turion 64 X2 TL-66 (K8) | exit 0; transcendental differences from the library; FSCALE split 80/80 |
| `amd-zen1-epyc-7551-a.txt`, `-b.txt` | AMD EPYC 7551 (Zen 1), two VMs | same as K8 |
| `amd-zen3-ryzen-5600x3d.txt` | AMD Ryzen 5 5600X3D (Zen 3) | same as K8 |
| `amd-zen4-ryzen-7945hx.txt` | AMD Ryzen 9 7945HX (Zen 4) | same as K8 |

All five AMD files carry identical digests on every configuration. The Intel file
differs from them on the eight transcendentals (masked and unmasked) and on FSCALE
with UE unmasked, which is the split recorded in `tools/x87-diff/README.md`.
The runs are single samples of 4,000 operand pairs per configuration; they do not
establish behavior outside the sampled operands.
