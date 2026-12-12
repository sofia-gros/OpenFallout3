# S2-F4-N3-ID374 — STATUS
Lane: identification of VA 00ad3ea0 (ledger-G345.tsv:374), extent 0x34, 5 checked decrefs +0x24/+0x20/+0x1c/+0x18/+0x08, wrapper 0xad4ff0 slot55 vtable 0xe8fe10 (DistantLODShaderProperty, 0x8c - incompatible)
Started: 2026-12-06
Stage: setup / routes pending
Authorization: git/build/test pre-authorized per brief; this lane is READ-ONLY identification (no code/ledger edits, no builds).
Stage: COMPLETE — IDENTIFIED (see step2-scratch-f4-n3-id374/FINDINGS.md)
Key break: 0xe8feec is a separate 2-slot vtable (not slot 55 of 0xe8fe10); its sole
reference is the inline ctor inside load function 0xad4230 (alloc 0x34, installs
0xe8feec, assigns all 5 Ref members); f3_decomp distantlodshaderproperty.cpp
LodResource/Resource layout matches offset-for-offset.
