# libc-check — C binary safety auditor (Step 9-11)

User direction (2026-12-23): *"any type of binary of c
it check if it safe or unsafe"*. `tools/libc-check`
is a Pirbaba program built on pirbaba-libc itself; the
audit API is `src/libc/check.prr`
(`libc_check_audit(path, report)`, Banglish
`libc_binary_jachai_koro`, Bangla
`লিবসি_বাইনারি_যাচাই_করো`).

## Usage

```
libc-check [--json] [--format human|json|sarif]
           [--depth N] [--exclude PATTERN]
           [--strict] [--quiet]
           [-r|--recursive] <binary-or-dir> [more...]
```

Exit code is the worst verdict: **0 SAFE, 1 WARNING,
2 UNSAFE, 3 MALFORMED**. Human report per file
(verdict, risk, ELF facts, imports, needed libraries,
graph, findings) or one JSON object per file with
`--json`. Unknown options exit 3; `--` ends options.

Step 10 modes:

- **`-r`/`--recursive <dir>...`** walks each tree
  with pirbaba-libc `opendir`/`readdir` (dogfood),
  audits ELF files only (magic sniff; non-ELF and
  other types skipped + counted), and prints a
  summary (safe/warning/unsafe/malformed/skipped/
  symlink_dirs/capped/audited counts, worst verdict,
  worst-offenders list of non-SAFE files) or a JSON
  summary object. Exit is the worst verdict found.
  Directory symlinks below the named root are
  counted (`symlink_dirs`), never followed; a
  symlink named as the root is followed, and file
  symlinks are audited through their target. Caps,
  enforced with a reason line in human mode (JSON
  summary carries `capped=1`): depth 16, 10000
  audited ELF files, 50000 visited entries. A named
  regular ELF file under `-r` is audited, a named
  non-ELF file is skipped + counted, a missing path
  verdicts MALFORMED. Summary also prints for
  `--quiet` and multi-file runs.
- **`--strict`** maps a WARNING worst verdict to
  exit 2 (UNSAFE class) for CI gating. Verdict text
  is unchanged; the summary records `strict=1`.
- **`--quiet`** prints only non-SAFE file reports
  plus the summary.

Step 11 modes (options apply to paths after them;
put options before paths):

- **`--depth N`** needed-library graph depth cap,
  0..16, default 4. `--depth 0` disables the graph,
  `--depth 1` is the Step 10 one-level behaviour.
  Invalid/missing values exit 3.
- **`--exclude PATTERN`** (repeatable) recursive
  scan only: `fnmatch` pattern matched against the
  full path and the basename; matching files are
  not audited and matching directories are not
  descended. Counted as `excluded` in the summary
  (human + JSON), separate from `skipped`.
- **`--format human|json|sarif`** output format
  (`--json` = `--format json`). SARIF is a minimal
  SARIF 2.1.0 log for code-scanning ingestion: one
  run, tool `libc-check` 0.11.0, rules
  `libc-check/unsafe` (error), `libc-check/warning`
  (warning), `libc-check/malformed` (error), one
  result per non-SAFE file (SAFE files produce no
  result), `artifactLocation.uri` = path as given.
  No summary line is printed in SARIF mode; exit
  code is still the worst verdict.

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
- **Hygiene** — RPATH/RUNPATH (any relative or empty
  entry = HIGH and floors WARNING; `$ORIGIN`/absolute
  entries are noted, risk +5, no floor since Step 10),
  setuid/setgid
  bits, world-writable, stripped, static (no
  interpreter/dynamic imports: import audit impossible,
  verdict capped at WARNING), imports outside the
  pirbaba-libc known surface (783 bound extern names,
  listed up to 20).

## Needed-library graph (Step 10-11, transitive)

Every audit resolves each `DT_NEEDED`, then
(Step 11) each resolved library's own `DT_NEEDED`,
transitively to the depth cap (default 4, `--depth`;
direct libraries are depth 1, shown as `[d1]`,
`[d2]`, ... in the graph section). Each unique
resolved path (or missing name) is processed once:
repeats print `already visited (cycle guard)`, so
library cycles (libA <-> libB) terminate. Node cap
256 unique libraries; hitting it truncates
expansion with a stated reason and floors WARNING.
Resolution per node uses that node's own
`DT_RPATH`/`DT_RUNPATH` (`$ORIGIN` = that node's
directory):
`DT_RPATH`/`DT_RUNPATH` entries first (`$ORIGIN` /
`${ORIGIN}` expanded to the binary's directory,
empty entry = current directory), then standard
system dirs (`/lib/x86_64-linux-gnu`,
`/usr/lib/x86_64-linux-gnu`, `/lib64`, `/usr/lib64`,
`/lib`, `/usr/lib`, `/usr/local/lib`).
`LD_LIBRARY_PATH` is deliberately not consulted,
and the audited binary's RUNPATH is not inherited
by transitive nodes (matching ld.so RUNPATH
semantics; DT_RPATH transitivity is not modelled).
A needed name containing `/` is used as-is. The
report's `graph:` section lists each library as
`[dN] name -> resolved path` + its own
CRITICAL/HIGH/MEDIUM import counts, `MISSING`,
`arch-mismatch` (resolved library for another
`e_machine`; imports not counted, not expanded), or
`already visited (cycle guard)`. JSON carries
`missing`, `resolved`, `graph_critical`,
`graph_high`, `graph_medium` (aggregated over all
depths, non-system libraries only), `graph_nodes`
(unique libraries processed) and `graph_depth`
(deepest level reached).

Verdict impact, exact, at any depth: a **missing**
needed library floors the verdict at WARNING
(+10 risk each, counted once per unique name).
CRITICAL/HIGH imports inside a resolved
**non-system** library (outside `/lib`, `/lib64`,
`/usr/lib`, `/usr/lib64`, `/usr/local/lib`) floor
WARNING (+15 risk). Dangerous imports inside a
**system** library are printed informationally and
do not move the verdict — that is the platform
baseline every binary shares (libc itself), not a
property of the audited binary. Graph node-cap
truncation floors WARNING.

## Own binaries verdict UNSAFE (measured, LC29)

pirbaba-libc's own demo/consumer/libc-check
binaries verdict UNSAFE under libc-check: the
splice (`byabohar libc;`) compiles the whole
wrapper surface into every consumer, so unused
wrappers' extern imports (`gets`-class CRITICAL
and `system`-class HIGH symbols among them)
survive into the binary. CI prints an
`own-binary <name> verdict=... critical=N high=N
dangerous: <names>` measurement line for
libc-check, demo and consumer on every run
(`scripts/check_fixtures.sh`). There is no
allowlist and no verdict gaming: the counts are
what they are until the compiler prunes dead
imports/code or consumers can splice a module
subset (LC29 in docs/PIRBABA_PROBLEMS.md). The
import presence is real; whether the code paths
are reachable is exactly what static import
auditing cannot prove either way.

## Verdict rules (exact)

Risk score 0–100: CRITICAL×25 + HIGH×15 + MEDIUM×5,
+15 no PIE, +20 exec stack (+10 unknown), +10 no
RELRO (+5 partial), +10 no canary (dynamic), +20
TEXTREL, +25 RWX, +15 relative RPATH (+5 noted
RPATH), +15 setuid/setgid, +10 world-writable,
+10 static, +10 per missing needed library,
+15 dangerous imports in a non-system needed lib.

- **UNSAFE**: RWX segment, TEXTREL, exec stack,
  ≥2 CRITICAL, ≥3 HIGH, CRITICAL with no PIE or no
  RELRO, setuid with CRITICAL/HIGH, or risk ≥ 60.
- **WARNING**: any CRITICAL/HIGH, ≥3 MEDIUM, missing
  PIE/NX/full-RELRO/canary, relative/empty RPATH
  entry, setuid, world-writable, static, ≥10 unknown
  imports, a missing needed library, or CRITICAL/HIGH
  imports inside a non-system needed library.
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
libc.so.6), own-binary measurement lines, and an
aarch64 cross-compiled fixture in the
cross-platform job. Step 10 fixtures: needed-library
graph (hardened main + safe `.so` → SAFE, dangerous
`.so` with gets/system → WARNING from the graph,
missing `.so` → WARNING + MISSING, exact JSON graph
counts), recursive tree (safe+warning+unsafe+text+
subdir+symlink-to-dir → exact summary counts and
exit 2, JSON summary exact, quiet suppresses SAFE
reports), strict exit mapping, quiet summary,
help/unknown-option handling. Step 11 fixtures:
transitive chain (main -> safe libchain -> danger
libdanger: WARNING default depth with `[d2]` graph
line and exact JSON graph_nodes/graph_depth, SAFE
at `--depth 1` and `--depth 0`), library cycle
A <-> B with system import in B (terminates,
cycle-guard line, WARNING), `--exclude` file/dir/
basename patterns with exact summary counts,
SARIF unsafe/safe/recursive/multi-file (rule ids,
levels, uri, no summary; JSON validity via jq when
present), invalid `--depth`/`--format`/`--exclude`
values exit 3. Step 9-10 fixture verdicts are
unchanged (summary lines gained `excluded=0`).

## Honest limits

Static analysis only. **SAFE means no known-bad
imports and hardening mitigations present — it is not
proof of no bugs, no malware, or safe behaviour.**
Packed/obfuscated binaries, dlopen'd payloads,
syscall-only code, and logic bugs are out of scope.
Import presence is not exploitability; absence is not
safety. Static binaries cannot be import-audited.
The needed-library graph is name-based (no ld.so
cache, no `LD_LIBRARY_PATH`, no DT_RPATH
transitivity, arch-mismatched resolutions reported
not counted and not expanded), depth-capped
(default 4) and node-capped (256) with stated
truncation. SARIF results carry verdict-level
rules only, not per-import locations. Recursive
scan caps (depth/files/entries) truncate with a
stated reason, never silently.
