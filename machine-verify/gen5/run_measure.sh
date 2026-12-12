#!/bin/bash
cd ~/workspace/openfallout3/machine-verify/gen5
python3 measure2.py m_lib.jsonl named-CRT named-Win32 named-intrinsic named-Gamebryo named-fnv-helper DAT-fnptr-global FUN-plain >> m_lib.log 2>&1
python3 measure2.py m_declonly.jsonl FUN-extern-decl-only >> m_declonly.log 2>&1
python3 measure2.py m_keyword.jsonl ident-keyword ident-CONSTANT >> m_keyword.log 2>&1
python3 measure2.py m_methodon.jsonl method-on-type >> m_methodon.log 2>&1
python3 measure2.py m_unknown.jsonl FUN-extern-unit-unknown --sample 95 >> m_unknown.log 2>&1
python3 measure2.py m_notfree.jsonl FUN-extern-not-free --sample 150 >> m_notfree.log 2>&1
python3 measure2.py m_namedother.jsonl named-other --sample 140 >> m_namedother.log 2>&1
python3 measure2.py m_fieldlike.jsonl ident-fieldlike ident-fieldlike-decomp --sample 240 >> m_fieldlike.log 2>&1
python3 measure2.py m_virtual.jsonl virtual --sample 240 >> m_virtual.log 2>&1
echo ALLDONE > measure_chain.done
