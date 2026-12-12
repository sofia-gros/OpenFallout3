# S2-W2-NISTREAM-RDATA STATUS

Lane: S2-W2-NISTREAM-RDATA (VM-side, read-only). Resolves the two canon
global values flagged unproven by lane S2-W2-NISTREAM (commit f95e88b,
worktree w13) in its ReadNifHeader port (`crates/fo3_nif/src/header.rs` /
`stream.rs`): `MIN_NIF_VERSION` (lane assumed the Gamebryo-documented
0x03010000) and `MIN_USER_VERSION` (lane assumed 0).

State: **COMPLETE — both values resolved with binary evidence
(2026-12-05).** No port code edited; a fix lane applies the values.

## Headline results

| Item | Lane assumption | Canon value (binary) |
|---|---|---|
| `MIN_NIF_VERSION` | 0x03010000 (3.1.0.0) | **0x04020100 (4.2.1.0)** — assumption was WRONG |
| `MIN_USER_VERSION` | 0 | **0** — assumption confirmed |

## Evidence source

- Binary: `~/workspace/openfallout3/playercam-work/Fallout3.exe`
  (md5 `cca1519163124089e768cfe336c416a5`, PE32, image base 0x400000;
  .text VA 0x00401000 / file off 0x400, raw size 0x999600;
  .rdata VA 0x00d9b000 / file off 0x999a00, raw size 0x1aa800;
  .data VA 0x00f46000 / file off 0xb44200, raw size 0x126800,
  virtual size 0x23579c — i.e. file-backed up to VA 0x0105c800, the rest
  of .data (to 0x0117b79c) is the zero-fill BSS tail).
- Canon function: `ReadNifHeader` @ **0x0082c470** (ledger-G069 row
  0082c470; f3_decomp `nistream.cpp`, namespace fnv_00a65400).
- **Naming caveat:** the f3_decomp extern suffixes
  (`g_uiNifMinVersion_011a9b08`, `g_uiNifMinUserVersion_011f478c`,
  `g_uiNifMaxVersion_011a9b0c`, `g_uiNifMaxUserVersion_011a9b10`) do NOT
  match the real operand addresses in this binary (those suffix
  addresses fall inside .rsrc). The binary's own compare operands are
  canon and are what is reported here.
- Method: objdump disassembly of ReadNifHeader; each compare
  instruction gives the absolute global address; values decoded from
  the file image; full-file operand scan for writes.
- Scratch kept in `~/workspace/openfallout3/step2-scratch-nistream-rdata/`:
  `disasm-0082c470.txt` (ReadNifHeader), `disasm-0082ba20.txt`
  (WriteHeader), `disasm-0082ce80-initglobals.txt`
  (initialize_stream_globals), `disasm-0082cf30-ctor.txt` (NiStream
  ctor), `disasm-108f100-refs.txt`, `values.txt`,
  `values-and-xrefs.txt`.

## Resolved values

| # | Item | Compare site VA (instruction) | Global VA | Section | Raw bytes | Value |
|---|---|---|---|---|---|---|
| 1 | `MIN_NIF_VERSION` | 0x0082c52b `cmp 0xf72bd0,%eax` (`3b 05 d0 2b f7 00`), `jae` = pass | 0x00f72bd0 | .data (file-backed, file off 0xb70dd0) | `00 01 02 04` | **0x04020100** |
| 2 | `MIN_USER_VERSION` | 0x0082c60b `cmp 0x108f10c,%eax` (`3b 05 0c f1 08 01`), `jae` = pass | 0x0108f10c | .data BSS tail (no file backing) | — (zero-fill) | **0** |

## Evidence details

### MIN_NIF_VERSION = 0x04020100

- In ReadNifHeader, the version just read into `this+0xd8`
  (`m_uiNifVersion`) is loaded at 0x82c526 (`mov (%ebx),%eax`,
  ebx = this+0xd8) and compared at 0x82c52b against the dword at
  **0x00f72bd0**; unsigned-below (`jae` not taken) sets error code 3 and
  the message at 0x00e212f8, verified in the image as
  `"NIF version is too old."` — so 0x00f72bd0 is the minimum bound.
- Value at 0x00f72bd0 (file off 0xb70dd0): bytes `00 01 02 04`,
  u32 LE = **0x04020100** = packed version 4.2.1.0.
- Cluster corroboration: the next two dwords are the other bounds of
  the same 3-dword table — 0x00f72bd4 = `07 00 02 14` = 0x14020007
  (MAX_NIF_VERSION; compare at 0x82c55d, fail message
  `"Unknown NIF version."` at 0x00e212e0; also the value WriteHeader
  0x0082ba20 emits, `push $0xf72bd4` at 0x82ba5e, and the NiStream ctor
  0x0082cf30 loads into this+0xd8) and 0x00f72bd8 = `0b 00 00 00` = 11
  (MAX_USER_VERSION; compare at 0x82c63d, fail message
  `"Unknown NIF user defined version."` at 0x00e21280; likewise written
  by WriteHeader and loaded by the ctor into this+0xdc). Max NIF
  20.2.0.7 and max user 11 are exactly the known Fallout 3 header
  values, which anchors the cluster reading.
- No runtime writes: the address pattern `d0 2b f7 00` occurs exactly
  once in .text (this compare) and exactly once in the whole file
  (file off 0x42b92d, the compare operand itself) — no store, no data
  pointer, no relocation entry. The file value is the runtime value.

### MIN_USER_VERSION = 0

- The user version (`StreamFileInfo`, `this+0xdc`) is loaded at
  0x82c605 (`mov 0xdc(%esi),%eax`) and compared at 0x82c60b against the
  dword at **0x0108f10c**; unsigned-below sets error code 3 and the
  message at 0x00e212a4, verified as
  `"NIF user defined version is too old."` — so 0x0108f10c is the
  minimum-user bound.
- 0x0108f10c lies in .data's BSS tail (VA ≥ 0x0105c800 has no file
  backing), so its initial value is **0**.
- No runtime writes found:
  - The address pattern `0c f1 08 01` occurs exactly once in the whole
    file — the compare operand itself (file off 0x42ba0d). No
    absolute-address store, no data pointer, no relocation entry.
  - Base+offset writes ruled out for the plausible base: the
    neighbouring global 0x0108f100 (start of this BSS cluster) is only
    ever accessed as a **byte** flag (`cmpb`/`movb` at 0x82a500,
    0x82a527, 0x82cf0d, 0x82cf1d, 0x82d106, 0x82fb06, 0x82fb95 — the
    one-shot last-loaded-path flag of GetLastLoadedFilePath); it is
    never loaded into a register as a base for a +0xc access.
  - The cluster initializer `initialize_stream_globals` @ 0x0082ce80
    writes 0x0108f100 (byte = 1), 0x0108f104 and 0x0108f108 (the two
    global-string pointers) but does **not** touch 0x0108f10c; the
    NiStream ctor @ 0x0082cf30 does not touch it either.
  - Residual caveat (stated precisely): an operand scan cannot exclude
    a store through a fully computed pointer that never materialises
    either the address or a nearby base as an immediate. No such
    candidate pattern exists in the NiStream unit; within static
    evidence the value stays 0 for the process lifetime.

## For the fix lane

- `MIN_NIF_VERSION: u32 = 0x04020100` — **replace** the assumed
  0x03010000 in the w13 port (header.rs / stream.rs ReadNifHeader
  path). Practical effect: NIF versions below 4.2.1.0 are rejected with
  error 3 / "NIF version is too old." (the assumed bound would have
  wrongly accepted 3.1.0.0–4.2.0.x files).
- `MIN_USER_VERSION: u32 = 0` — the lane's assumption was correct; the
  check `StreamFileInfo < 0` never fires for an unsigned value, matching
  canon behaviour (the bound exists in code but is inert).
- Bonus (already known to the lane, reconfirmed here from the same
  cluster): MAX_NIF_VERSION = 0x14020007 @ 0x00f72bd4,
  MAX_USER_VERSION = 11 @ 0x00f72bd8.
