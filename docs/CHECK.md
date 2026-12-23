# libc-check — C binary safety auditor (Step 9)

User direction (2026-12-23): *"any type of binary of c
it check if it safe or unsafe"*. `tools/libc-check`
is a Pirbaba program built on pirbaba-libc itself; the
audit API is `src/libc/check.prr`
(`libc_check_audit(path, report)`, Banglish
`libc_binary_jachai_koro`, Bangla
`লিবসি_বাইনারি_যাচাই_করো`).

## Usage

```
libc-check [--json] <binary> [more binaries...]
```

Exit code is the worst verdict: **0 SAFE, 1 WARNING,
2 UNSAFE, 3 MALFORMED**. Human report per file
(verdict, risk, ELF facts, imports, needed libraries,
findings) or one JSON object per file with `--json`.

## What it parses

Any ELF: ELF32/ELF64, little/big endian, any
`e_machine` (x86_64, aarch64, i386, arm, riscv, ppc64,
s390x, mips named; others reported by number),
ET_EXEC/ET_DYN/ET_REL. Program headers (PT_INTERP,
PT_DYNAMIC, PT_GNU_STACK, PT_GNU_RELRO, PT_LOAD),
dynamic section (DT_NEEDED, DT_RPATH/RUNPATH,
DT_BIND_NOW/FLAGS, DT_TEXTREL, DT_HASH/DT_GNU_HASH
symbol counts), dynamic symbol imports, section
headers (stripped detection, `.dynsym` fallback for
ET_REL), file mode bits. Every offset/count is
bounds-checked: truncated or hostile files verdict
MALFORMED with a reason, never crash (CI-proven with
truncated/text/empty fixtures).

## Checks

- **Dangerous imports** — curated 129-symbol table
  (`libc_check_table_count()`): CRITICAL known-unbounded
  (`gets`, `strcpy`, `strcat`, `sprintf`, `vsprintf`,
  `stpcpy`, wide twins), HIGH command-exec/injection/
  privilege surface (`system`, `popen`, `exec*`,
  `ptrace`, `dlopen`/`dlsym`, `mprotect`, `scanf`
  family, `alloca`, `setuid` family, module/mount/
  namespace syscalls…), MEDIUM bounded-but-misusable
  (`memcpy`, `strncpy`, `printf` family, `rand`,
  `mktemp`, `crypt`…), INFO noteworthy surface
  (`malloc`, `open`, `socket`, `mmap`, `fork`…).
  Fortified `__*_chk` imports score 0 and count as
  FORTIFY evidence.
- **Mitigations** — PIE (ET_DYN + interpreter; shared
  libraries reported separately), NX (PT_GNU_STACK
  non-exec; missing header flagged, exec stack is
  CRITICAL), RELRO partial/full (PT_GNU_RELRO +
  BIND_NOW), stack canary (`__stack_chk_fail` import),
  FORTIFY (`_chk` imports), DT_TEXTREL, RWX PT_LOAD.
- **Hygiene** — RPATH/RUNPATH (relative or empty entry
  = HIGH; `$ORIGIN`/absolute = noted), setuid/setgid
  bits, world-writable, stripped, static (no
  interpreter/dynamic imports: import audit impossible,
  verdict capped at WARNING), imports outside the
  pirbaba-libc known surface (783 bound extern names,
  listed up to 20).

## Verdict rules (exact)

Risk score 0–100: CRITICAL×25 + HIGH×15 + MEDIUM×5,
+15 no PIE, +20 exec stack (+10 unknown), +10 no
RELRO (+5 partial), +10 no canary (dynamic), +20
TEXTREL, +25 RWX, +15 relative RPATH (+5 any RPATH),
+15 setuid/setgid, +10 world-writable, +10 static.

- **UNSAFE**: RWX segment, TEXTREL, exec stack,
  ≥2 CRITICAL, ≥3 HIGH, CRITICAL with no PIE or no
  RELRO, setuid with CRITICAL/HIGH, or risk ≥ 60.
- **WARNING**: any CRITICAL/HIGH, ≥3 MEDIUM, missing
  PIE/NX/full-RELRO/canary, any RPATH, setuid,
  world-writable, static, or ≥10 unknown imports.
- **SAFE**: none of the above.
- **MALFORMED**: unreadable, not ELF, bad class/data,
  truncated header, program headers out of bounds,
  too small/large (>256 MiB).

## CI proof

`scripts/check_fixtures.sh` compiles C fixtures in CI
(`tools/libc-check/fixtures/`): safe.c (PIE + canary +
FORTIFY + full RELRO → SAFE), warning.c (PIE+NX,
strcpy, no canary → WARNING), unsafe.c (gets/strcpy/
strcat/sprintf/system, no-PIE, exec stack → UNSAFE),
static.c (→ WARNING, imports unknown), malformed
truncated/text/empty (→ MALFORMED, exit exactly 3),
JSON mode, readelf agreement (GNU_STACK/GNU_RELRO/
gets import), real-world samples (`/bin/true`,
libc.so.6, the demo binary), and an aarch64
cross-compiled fixture in the cross-platform job.

## Honest limits

Static analysis only. **SAFE means no known-bad
imports and hardening mitigations present — it is not
proof of no bugs, no malware, or safe behaviour.**
Packed/obfuscated binaries, dlopen'd payloads,
syscall-only code, and logic bugs are out of scope.
Import presence is not exploitability; absence is not
safety. Static binaries cannot be import-audited.
