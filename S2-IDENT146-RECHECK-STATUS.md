# S2-IDENT146-RECHECK — STATUS: COMPLETE（146行を原典側から行ごとに再検証：RELEASABLE 61 / OWNER-UNKNOWN 83 / FIELD-ONLY 2 / OTHER-BLOCKED 0）

レーン: VM のみ（PC 未使用、読み取り専用、台帳・コード変更なし）。対象は IDENT 保留147行から ledger-G068.tsv:186（同定済み、callee 側の別件）を除いた146行。前回の「保留は正当」という総括は信用せず、全行について原典（f3_decomp）の実物——units.json のシンボルと帰属ファイル、原典ソース内の本体（`// @f3` / `// @fnv` / `// @f3twin` マーカー位置の宣言＋定義）、本体が触るオフセット、wave-2 の呼び出し元・vtable 証拠——から行ごとに再導出した。証拠データ: ~/workspace/openfallout3/step2-scratch-ident146-recheck/（extract.py、dossiers.json、classify.py、classified.json）。

## 結論（先に要点）
- **146行全行で、関数の本体（計算）は原典に完全に存在する。** 全行とも3〜16バイトの小さな本体（定数返し、グローバル読み書き、固定オフセットのフィールド読み書き、フラグ設定、1回呼び出しの転送）で、原典ソースに byte 照合済みの形で書かれている。「何をする関数か分からない」行は1つもない。
- **RELEASABLE 61行**: 保留が下書きの障害にならない行。内訳は (i) 自由関数（定数返し・グローバル読み書き・恒等関数・転送）で、そもそも「所有クラス」という概念が要らない行、(ii) リンカの同一コード折り畳み（ICF）で多数の vtable に共有された本体——本体と全配置先（クラス・スロット）が原典側で列挙済みで、「最初に定義したクラス」はバイナリ内に存在しない事実なので、同定すべきものが残っていない行。
- **OWNER-UNKNOWN 83行**: 本体とオフセット契約は完全だが、原典が入れ物を仮名（`O_<va>`、`StandIn`、FNV 由来クラス名など）でしか与えておらず、呼び出し元・近傍・vtable の証拠でも実在の1クラスに絞れない行。分からないのは計算ではなく「移植側のクラスモデルのどこに置くか」。
- **FIELD-ONLY 2行**: 置き場所まで確定していて、フィールドの意味だけが原典のどこにも書かれていない行（S005:192、S022:312）。
- **OTHER-BLOCKED 0行**: 本体欠落・到達不能な呼び出し先など、その他の理由で止まっている行はなかった。

## 判定基準（今回適用した物差し）
- RELEASABLE: ファイル帰属・配置・呼び出し関係・（アクセサでは）オフセットと型まで原典証拠で確定し、下書きに発明が要らない行。仮名であること自体は、配置を妨げない場合は障害と数えない（自由関数、ICF 折り畳み）。
- FIELD-ONLY: 所有者（オブジェクト）まで使用箇所から一意に確定するが、触るフィールドの意味だけ不明な行。
- OWNER-UNKNOWN: 原典の入れ物自体が仮名で、真の所有クラスを原典証拠から確定できない行。
- OTHER-BLOCKED: 上記以外。

## 集計
| 分類 | 行数 |
|---|---|
| RELEASABLE | 61 |
| OWNER-UNKNOWN | 83 |
| FIELD-ONLY | 2 |
| OTHER-BLOCKED | 0 |
| 合計 | 146 |

RELEASABLE 61行の内訳: ICF 折り畳み行 37行（vtable presence 2〜8,673件、スロットと所有クラス群は列挙済み）、自由関数 24行（グローバル読み書き 14行、定数返し・恒等・変換スタブ 7行、転送 2行、仮名構造体へのフラグ操作 1行）。

## 行ごとの表
（分類列の凡例: RELEASABLE＝下書きへ回せる / FIELD-ONLY＝フィールドの意味のみ不明 / OWNER-UNKNOWN＝所有クラスのみ不明。本体列は原典の定義から起こした計算の要約、「同定できていないもの」列はその行で残っているものを正確に1つだけ書いた。）
| 台帳 | 行 | VA | 分類 | 本体（計算） | 同定できていないもの（正確に1つ） |
|---|---|---|---|---|---|
| ledger-G020.tsv | 148 | 0076b3f0 | RELEASABLE | setter: *(int*)(this+0x154) = arg | none — body is ICF-folded across 3 vtables (slots 6, 18); body and every placement are enumerated in canon. No unique defining owner exists in the binary by construction (linker fold), so there is nothing further to identify. |
| ledger-G020.tsv | 171 | 0076be70 | OWNER-UNKNOWN | returns &sub070c — address of the member subobject at +0x70c | the real class of canon's `StandIn` (a full-page unk layout). No vtable presence, callers/neigbours do not pin a class. |
| ledger-G020.tsv | 179 | 0076c8e0 | OWNER-UNKNOWN | getter: return *(int*)(this+0x5b4) > 0 | the owner class: 45 call sites span TESObjectDOOR / Actor / Character / Creature / PlayerCharacter / MovementTaskData families and do not converge on one class; canon owner is the stand-in O_76c8e0. |
| ledger-G020.tsv | 184 | 0076cc00 | OWNER-UNKNOWN | setter: *(char*)(this+0x6b8) = arg | the owner class (stand-in O_0076cc00); PlayerCharacter neighbours are circumstantial only. |
| ledger-G020.tsv | 203 | 0076d290 | OWNER-UNKNOWN | getter: return *(char*)(this+0x634) != 0 | the owner class (stand-in O_76d290). |
| ledger-G020.tsv | 214 | 0076d7f0 | RELEASABLE | free function: DAT_0107a0d4->flag (byte at +0x2 of the pointed-to object) = 1 | none — free function in a known file; the global it touches is positionally identified (0x0107a0d4). The global's original name is a label, not computation. |
| ledger-G020.tsv | 222 | 0076db40 | OWNER-UNKNOWN | setter: *(unsigned char*)(this+0x7a4) = 0 | the owner class (canon stand-in StandIn_76db40). |
| ledger-G020.tsv | 230 | 0076de80 | RELEASABLE | free function: DAT_0107a104->flag (bool at +0x58c) = false | none — free function; global positionally identified (0x0107a104). |
| ledger-G020.tsv | 375 | 0077b320 | RELEASABLE | getter: return *(int*)(this+0x140) | none — ICF-folded across 4 vtables (slots 2, 98, 305); body and all placements enumerated. |
| ledger-G021.tsv | 328 | 007ddb80 | OWNER-UNKNOWN | setter: *(char*)(this+0x76) = arg | the owner class (stand-in O_7ddb80); caller owners are the whole Actor family, not one class. |
| ledger-G021.tsv | 33 | 007c3280 | OWNER-UNKNOWN | method: calls FUN_007c2870(); return this | the owner class: canon's `Owner` (namespace helper7c) is a stand-in with a reconstructed combat-data layout (action/armor/health/object fields); its real class is not named anywhere in canon, and the callee FUN_007c2870 is likewise stand-in-named (VA known). |
| ledger-G022.tsv | 221 | 007f1400 | OWNER-UNKNOWN | getter: return *(float*)(this+0x8c) | the owner class (stand-in Obj_7f1400). |
| ledger-G022.tsv | 255 | 007f3270 | OWNER-UNKNOWN | setter: *(int*)(this+0x84) += arg | the owner class (stand-in O_7f3270). |
| ledger-G022.tsv | 265 | 007f8824 | RELEASABLE | free function: return DAT_00f71430 (global int, initial value −4) | none for the function — it is a free function in a known file and its computation is complete. (The global at 0x00f71430 itself has no canon name; it is positionally identified, which is all a port of this getter needs.) |
| ledger-G022.tsv | 314 | 007faff0 | OWNER-UNKNOWN | setter: byte at +0x21 = 1 | the owner class (stand-in S_007faff0); the single BGSMoviePlayer caller anchor is circumstantial. |
| ledger-G022.tsv | 347 | 0083ec20 | RELEASABLE | free function: DAT_00f73164 = arg | none — free function; global positionally identified. |
| ledger-G022.tsv | 348 | 0083ec30 | RELEASABLE | free function: DAT_00f73168 = arg | none — free function; global positionally identified. |
| ledger-G025.tsv | 127 | 0090b210 | OWNER-UNKNOWN | getter: return (unsigned short at +0x9c) + (int at +0xa8) | the owner class (stand-in O90b210); callers split between bhkLiquidAction and hkpConstrainedSystemFilter families. |
| ledger-G025.tsv | 148 | 0090c750 | OWNER-UNKNOWN | setter: *(float*)(this+0x84) = arg | the owner class (stand-in O90c750). (Ledger symbol field is blank for this row — a form defect only; VA, file and trace all match canon.) |
| ledger-G025.tsv | 149 | 0090c760 | OWNER-UNKNOWN | setter: *(float*)(this+0x88) = arg | the owner class (stand-in O90c760). (Ledger symbol field blank — form defect only.) |
| ledger-G025.tsv | 192 | 0090efc0 | RELEASABLE | stub: return 0x16 (22), no state read | none — folded body present in 2 vtables at slot 9 (Havok shape classes); body and placements enumerated. |
| ledger-G025.tsv | 27 | 00902500 | OWNER-UNKNOWN | getter: return *(int*)(this+0x18c) | the owner class (stand-in Obj902500): sole call site is a free function in hkpworld.cpp and the VA neighbours are hkpRigidBody / hkpShapePhantom — two different candidate classes. |
| ledger-G040.tsv | 113 | 00840c30 | RELEASABLE | free function: return DAT_0108f47c (global int) | none — free function (f3twins file: body byte-matched from the New Vegas twin set); global positionally identified. |
| ledger-G040.tsv | 114 | 0086a880 | RELEASABLE | free function: return DAT_01090a4c (global int) | none — free function; global positionally identified. |
| ledger-G040.tsv | 319 | 0076cc10 | RELEASABLE | free function: return DAT_0107ba5b (global unsigned char) | none — free function; global positionally identified. |
| ledger-G040.tsv | 321 | 0089f4f0 | RELEASABLE | free function: return DAT_01091cec (global unsigned char) | none — free function; global positionally identified. |
| ledger-G040.tsv | 366 | 0076ceb0 | RELEASABLE | free function: DAT_0107ba65 = arg (char) | none — free function; global positionally identified. |
| ledger-G041.tsv | 117 | 008d40b0 | RELEASABLE | free function: p->w /= 0x40 (unsigned short at +0xc of the parameter struct) | none for the function — free function in a known file; canon gives the parameter struct's complete layout contract (14 bytes, flag word at +0xc) as stand-in S_008d40b0, and the function's address is stored in a .data table (0x00f79488). Only the struct's original name is missing, which does not change the computation. |
| ledger-G041.tsv | 130 | 008e8b00 | RELEASABLE | stub: return 96 | none — ICF-folded across 3 vtables at slot 42 (NiObject-family classes); placements enumerated. |
| ledger-G041.tsv | 152 | 009479b0 | RELEASABLE | stub: return 0x14 (20) | none — ICF-folded across 14 vtables (slots 11, 42); placements enumerated. |
| ledger-G041.tsv | 46 | 007527c0 | RELEASABLE | free forwarder: p->FUN_006f8d60() | none for the function — free stdcall forwarder in a known file; all 22 call sites are in HighProcess functions (wave-2 caller analysis), and the callee is VA-identified. The parameter type is a canon stand-in (C_007527c0) whose only relevant contract is the forwarded method. |
| ledger-G041.tsv | 47 | 0076b210 | OWNER-UNKNOWN | method: calls FUN_0076ac80() on this | the owner class (stand-in C_0076b210); the callee is also stand-in-named (VA known). |
| ledger-G041.tsv | 50 | 0078bd10 | RELEASABLE | free function: return DAT_0107c04c (global float) | none — free function; global positionally identified. |
| ledger-G041.tsv | 53 | 007f3a90 | RELEASABLE | free thunk: FUN_007f3a50(p) | none — free forwarder; callee VA-identified (itself a stand-in-named canon function, drafted as its own row). |
| ledger-G060.tsv | 52 | 007e1050 | RELEASABLE | stub: return 5 (argument ignored) | none — folded body in 4 vtables (slots 4, 58); canon file is the named original niboolinterpolator.cpp; body and placements enumerated. |
| ledger-G063.tsv | 132 | 00811480 | OWNER-UNKNOWN | getter: return (char*)this + 32 | the owner class: canon's FnvCpu_FUN_00eae700_CpuObject is an FNV placeholder. The file (niintersector.cpp) pins the intersector subsystem, but no unique class is determined. |
| ledger-G063.tsv | 133 | 00811490 | RELEASABLE | getter: return (char*)this + 44 | none — ICF-folded across 14 vtables (slots 48, 125; common bases BaseFormComponent / TESForm); body and placements enumerated. |
| ledger-G063.tsv | 178 | 008257f0 | RELEASABLE | stub: return false | none — trivial body folded across 2,380 vtable presences; no unique defining owner exists in the binary by construction. |
| ledger-G063.tsv | 182 | 00923040 | RELEASABLE | stub: return −1 | none — ICF-folded across 3 vtables at slot 11 (hkStreamReader family); placements enumerated. |
| ledger-G063.tsv | 183 | 0095b0b0 | OWNER-UNKNOWN | getter: return *(float*)(this+0x1c) | the owner class: FNV placeholder (FnvCpu_FUN_00eae6f0_CpuObject) in niintersector.cpp; subsystem pinned, unique class not determined. |
| ledger-G063.tsv | 65 | 00802330 | RELEASABLE | stub: return 2 | none — folded across 17 vtable presences; placements enumerated. Canon file is the named original nicapsulebv.cpp. |
| ledger-G068.tsv | 23 | 00882710 | RELEASABLE | stub: return false (argument ignored) | none — trivial body folded across 483 vtable presences; no unique defining owner exists by construction. |
| ledger-G068.tsv | 403 | 007f9230 | RELEASABLE | stub: return 0 (three arguments ignored) | none — ICF-folded across 8 vtables; placements enumerated. |
| ledger-G069.tsv | 213 | 008404e0 | OWNER-UNKNOWN | fastcall with explicit self: return *(int*)(self+0x4c) | the class of the self object: canon writes it as a free fastcall function in nitristripsdata_o2_variant.cpp, and the two caller contexts (NiDX9Renderer, hkNiTriStripsShape) conflict. |
| ledger-G069.tsv | 436 | 0093e450 | OWNER-UNKNOWN | getter: return const int& at +0x08 | the owner class (stand-in FUN_00a62660_cls) in nitexture.cpp. |
| ledger-G069.tsv | 50 | 0082a040 | OWNER-UNKNOWN | setter: *(int*)(this+0x3b8) = arg | the owner class (stand-in FUN_00a632e0_shell) in niskindata.cpp. |
| ledger-G070.tsv | 42 | 00860380 | RELEASABLE | stub: return 9 | none — ICF-folded across 2 vtables (slots 13, 35); placements enumerated. |
| ledger-G105.tsv | 5 | 00923030 | RELEASABLE | stub: return 1 (arguments ignored) | none — ICF-folded across 3 vtables (hkStreamReader family); canon file is the named original hkmemorysystem.cpp. |
| ledger-G232.tsv | 2 | 00896c00 | RELEASABLE | getter: return *(int*)(this+0x34) | none — ICF-folded across 8 vtables (slots 7, 33, 37, 116) in hkpconvexlistshape.cpp context; body and placements enumerated. |
| ledger-G236.tsv | 2 | 00919ef0 | OWNER-UNKNOWN | getter: return *(int*)(this+0x10) | the owner class: canon's FnvShapeGetter is a stand-in subclass of hkpSphereRepShape placed in hkpmultisphereshape.cpp; canon never states the real class. |
| ledger-G241.tsv | 2 | 0090e7b0 | RELEASABLE | stub: return −1 (arguments ignored) | none — ICF-folded across 18 vtables at slot 6 (hkpShape family); placements enumerated. |
| ledger-G244.tsv | 3 | 0090e9a0 | RELEASABLE | stub: *p = 0 (writes one byte through the out-pointer) | none — ICF-folded across 2 vtables (slots 2, 13); placements enumerated. |
| ledger-G261.tsv | 4 | 00923020 | RELEASABLE | stub: return 1 | none — ICF-folded across 2 vtables at slot 8 (hkStreamReader family); placements enumerated. |
| ledger-G270.tsv | 2 | 007efe40 | RELEASABLE | stub: return 0xc (12) | none — ICF-folded across 2 vtables; placements enumerated. |
| ledger-G280.tsv | 3 | 007ee830 | RELEASABLE | stub: return 13 | none — ICF-folded across 3 vtables; placements enumerated. |
| ledger-G289.tsv | 8 | 008f8400 | OWNER-UNKNOWN | setter: *(char*)(this+0xbe) = arg | the owner class (stand-in FUN_00c86420_Class) in hkpmotion.cpp. |
| ledger-G294.tsv | 12 | 009021e0 | OWNER-UNKNOWN | init-like: *(int*)(this+0) = 70; return this | the owner class (stand-in FUN_00c90f30_Class) in hkpworld.cpp; the single call site has no identified caller owner. |
| ledger-G294.tsv | 69 | 00921b90 | RELEASABLE | stub: *output = 0 (one byte through the out-pointer) | none — ICF-folded across 22 vtables; placements enumerated. |
| ledger-G345.tsv | 147 | 00830ca0 | OWNER-UNKNOWN | getter: return *(int*)(this+0x2c) (argument ignored) | the owner class (stand-in FUN_00a66960_cls); the single NiUVController caller anchor is circumstantial. |
| ledger-G345.tsv | 168 | 0083cb50 | OWNER-UNKNOWN | getter: return *(unsigned short*)(this+0x26) | the owner class (stand-in FUN_00a727b0_Class). |
| ledger-G345.tsv | 200 | 008491f0 | RELEASABLE | free function: DAT_011f4aa8 = BuildSqrtLut() | none — free function; the callee BuildSqrtLut is real-named in canon and the global is positionally identified. |
| ledger-G345.tsv | 243 | 00850cc0 | OWNER-UNKNOWN | init-like: *(unsigned short*)(this+0) = 0; return this | the owner class (stand-in FUN_00a84c60_cls). |
| ledger-G345.tsv | 285 | 0085e200 | RELEASABLE | getter: return *(unsigned short*)(this+0x50) | none — ICF-folded across 6 vtables at slot 36 (NiGeometryData family); placements enumerated. |
| ledger-G345.tsv | 324 | 0086b750 | OWNER-UNKNOWN | getter: return *(unsigned char*)(this+0x08) != 0 | the owner class (stand-in FUN_00aa0ff0_cls). |
| ledger-G345.tsv | 344 | 0089ffa0 | OWNER-UNKNOWN | getter-with-side-effect: byte at +0x21 = 1; return *(void**)(this+0x10) | the owner class (stand-in FUN_00aa2d60_cls). |
| ledger-G348.tsv | 16 | 00887da0 | RELEASABLE | stub: return 0 | none — trivial body folded across 8,673 vtable presences; no unique defining owner exists by construction. |
| ledger-G348.tsv | 229 | 00901e10 | RELEASABLE | free function: return &DAT_012683f4 (address of the CpuOpaque global) | none — free function; the global is positionally identified. |
| ledger-G348.tsv | 288 | 0091dd50 | OWNER-UNKNOWN | twin function: return (int*)((char*)pThis + 0x74) | the class of pThis: canon literally names the parameter type `SomeClass`. The twin at 0x004a4bc0 is the same body under another stand-in, so the twin adds no identification. |
| ledger-G348.tsv | 289 | 0091dda0 | OWNER-UNKNOWN | getter: return (char*)this + 16 | the owner class: FNV placeholder (FnvCpu_FUN_00cac950_CpuObject). |
| ledger-G348.tsv | 290 | 0091ddd0 | OWNER-UNKNOWN | getter: return *(void**)(this+0x30) | the owner class (stand-in FUN_00cac980_class; full field layout is given, the class itself is a placeholder). |
| ledger-G348.tsv | 291 | 0091dde0 | OWNER-UNKNOWN | getter (real method name Get): return *(int*)(this+0x30) | the owner class: canon's GetterCAC990 is an FNV-derived placeholder name. The struct layout (fields to +0x30) and the computation are fully given; the true class is not determinable from canon. |
| ledger-G349.tsv | 121 | 0094df00 | RELEASABLE | stub: return 64 | none — ICF-folded across 9 vtables at slot 42 (bhkRefObject family); placements enumerated. |
| ledger-G349.tsv | 137 | 009509e0 | RELEASABLE | stub: return 0x20 (32) | none — ICF-folded across 6 vtables at slot 42; placements enumerated. |
| ledger-G349.tsv | 150 | 00959c80 | OWNER-UNKNOWN | fastcall with explicit self: *(float*)(self+0xf8) = arg | the class of the self object; the single hkRagdollConstraintCinfo caller anchor is circumstantial. |
| ledger-G349.tsv | 153 | 00959f80 | OWNER-UNKNOWN | getter: return *(int*)(this+0xe0) | the owner class (stand-in FUN_00cdea20_cls); caller anchor (hkRagdollConstraintCinfo) circumstantial. |
| ledger-G349.tsv | 155 | 0095a000 | OWNER-UNKNOWN | twin getter: return *(int*)(this+0xe8) | the owner class: canon's F3Twin_0095a000 derives from another stand-in (FUN_00cdea80_cls), and the twin at 0x0073b180 is the same stand-in family — no real class anywhere in the chain. |
| ledger-G349.tsv | 33 | 008e90c0 | RELEASABLE | stub: return 28 | none — ICF-folded across 3 vtables at slot 42; placements enumerated. |
| ledger-G349.tsv | 48 | 0093e470 | RELEASABLE | free function: return &g_012685e0 (address of a global int) | none — free function; global positionally identified (canon even names it g_012685e0). |
| ledger-G351.tsv | 350 | 00811470 | OWNER-UNKNOWN | getter: return *(float*)(this+0x1c) | the owner class (stand-in FUN_00e39e80_class). |
| ledger-G351.tsv | 7 | 0078bd80 | OWNER-UNKNOWN | getter: return (char*)this + 128 | the owner class: canon's CpuObject in namespace fnv_00de4e00 is a placeholder. |
| ledger-S019.tsv | 185 | 007961c0 | RELEASABLE | stub: return true (arguments ignored) | none — trivial body folded across 30 vtable presences; no unique defining owner exists by construction. |
| ledger-S019.tsv | 257 | 00798580 | OWNER-UNKNOWN | getter: return *(int*)(*(void**)(this+0x9c) + 0x68) — int at +0x68 of the inner object pointed to at +0x9c | both classes (outer stand-in O_798580 and inner In_798580) are placeholders. |
| ledger-S019.tsv | 287 | 00799400 | OWNER-UNKNOWN | setter: flags[index] = 0, flags = byte array at +0x140 | the owner class (stand-in Obj in namespace f3m_00799400). |
| ledger-S019.tsv | 291 | 007995a0 | OWNER-UNKNOWN | getter: return *(char*)(*(void**)(this+0x9c)) — first byte of the inner object | both classes are stand-ins (O_7995a0 / In_7995a0). |
| ledger-S019.tsv | 292 | 007995b0 | OWNER-UNKNOWN | getter: return *(int*)(*(void**)(this+0x9c) + 0x74) | both classes are stand-ins (O_7995b0 / In_7995b0). |
| ledger-S020.tsv | 179 | 007ab510 | OWNER-UNKNOWN | getter: return *(int*)(*(void**)(this+0x04) + 0xbc) | both classes are stand-ins (O_7ab510 / In_7ab510). Caller owners span the whole CombatProcedure family. |
| ledger-S020.tsv | 180 | 007ab520 | OWNER-UNKNOWN | getter: return *(int*)(*(void**)(this+0x04) + 0xc0) | both classes are stand-ins (O_7ab520 / In_7ab520). |
| ledger-S020.tsv | 80 | 007a65e0 | OWNER-UNKNOWN | getter: return DAT_00f6fe2c[this->idx] — global table indexed by the int member at +0x04 | the owner class (stand-in O_7a65e0); the global table itself is positionally identified. |
| ledger-S001.tsv | 166 | 00405e40 | RELEASABLE | getter: return &m — address of the void* field at +0x6c | none — ICF-folded across 2 vtables (slots 10, 99; common bases include TESForm / TESModel family); body, offset and placements enumerated. |
| ledger-S002.tsv | 126 | 00424320 | RELEASABLE | getter: return *(int*)(this+0x1a0) | none — ICF-folded across 3 vtables (slots 122, 463); body, offset and placements enumerated. |
| ledger-G011.tsv | 140 | 0046c650 | RELEASABLE | stub: return 0x18 (24) | none — free constant function, also ICF-folded across 3 vtables; body and placements enumerated. |
| ledger-S005.tsv | 4 | 004c0150 | OWNER-UNKNOWN | getter: return the float field of the object (wave-2 offset +0x28) | the owner class: canon models it only as stand-ins (S_004c0150 / Runtime1014 cluster) inside the land file f3blk_004c0000; callers (FUN_004d4f20 family) are land-code methods but the receiver's real class is never named. |
| ledger-S005.tsv | 5 | 004c0160 | OWNER-UNKNOWN | getter: return the float field (wave-2 offset +0x3c) | the owner class (stand-in S_004c0160); caller FUN_004d4f60 is a land-file method, receiver class unnamed. |
| ledger-S005.tsv | 6 | 004c0170 | OWNER-UNKNOWN | getter: return the float field (wave-2 offset +0x38) | the owner class (stand-in S_004c0170); caller FUN_004d4fa0 is a land-file method, receiver class unnamed. |
| ledger-S005.tsv | 192 | 004d2b20 | FIELD-ONLY | getter: return the char field at +0x1f | only the meaning of the +0x1f byte. The owner object IS pinned by usage: every call site (in land code in the same file) calls it on TESObjectLAND base/layer data entries — data->base[a] and data->layers[a][0..5] — so the port-side home is determined; what the byte signifies is not stated anywhere in canon. |
| ledger-S007.tsv | 19 | 005010d0 | OWNER-UNKNOWN | getter: return *(float*)(this+0xc8) | the owner class: canon's WorldSpace1313 is a descriptive stand-in; callers are TESObjectLAND-cluster functions whose ecx comes from a preceding call's return value, and canon models the pair (1313/1314) as two distinct types, so a unique real class (TESWorldSpace or another) is not determined. |
| ledger-S007.tsv | 20 | 005010e0 | OWNER-UNKNOWN | getter: return *(float*)(this+0xcc) | the owner class: stand-in WorldSpace1314, sibling of the 1313 stand-in; unique real class not determined. |
| ledger-S009.tsv | 362 | 00550740 | RELEASABLE | getter: return *(unsigned int*)(this+0x118) | none — ICF-folded across 8 vtables (slots 22, 83, 90); body, offset and placements enumerated. |
| ledger-S016.tsv | 14 | 006c0eb0 | RELEASABLE | stub: return 3 (char) | none — ICF-folded across 2 vtables at slot 11 (QueuedFile family); placements enumerated. |
| ledger-G018.tsv | 116 | 0070c910 | RELEASABLE | getter: return *(int*)(this+0x194) | none — ICF-folded across 5 vtables (slots 22, 180; common bases ActorValueOwner / TESForm family); body, offset and placements enumerated. |
| ledger-S018.tsv | 250 | 0072a410 | RELEASABLE | stub: return 5 (unsigned short; argument ignored) | none — free constant function in a known file; its sole call site is inside a PlayerCharacter method with the receiver a member subobject, so even the usage context is known. |
| ledger-S018.tsv | 500 | 0073b340 | RELEASABLE | getter: return self[0x18B] (char at +0x18B) | none — ICF-folded across 3 vtables (slots 50, 420); body, offset and placements enumerated. |
| ledger-S018.tsv | 505 | 0073b3a0 | RELEASABLE | getter: return *(unsigned char*)(this+0x18c) | none — ICF-folded across 3 vtables (slots 51, 285); body, offset and placements enumerated. |
| ledger-G020.tsv | 60 | 00765430 | OWNER-UNKNOWN | getter: return *(float*)(this+0x640) (with a setter pair at the same offset) | the owner class: 33 call sites are player-centric and canon's stand-in struct is a partial Actor-like reconstruction (it contains GetParentCell / m_pParentCell / GetProgress), but the evidence narrows only to the Actor / PlayerCharacter family — not one class. The +0x640 float's meaning is likewise unstated. |
| ledger-G022.tsv | 125 | 007eb080 | OWNER-UNKNOWN | getter: return *(int*)(this+0xb0) | the owner class (stand-in O_007eb080); callers are process/interaction functions and the neighbours are DetailedActorPathHandler / MiddleLowProcess — no unique class. |
| ledger-G025.tsv | 122 | 0090afa0 | OWNER-UNKNOWN | getter: return &field — address of the int at +0x98 | the owner class (stand-in Obj90afa0). No call sites at all; neighbours are hkpRigidBody / hkpShapePhantom. (Ledger symbol field is blank for this row — form defect only.) |
| ledger-G025.tsv | 123 | 0090afb0 | OWNER-UNKNOWN | getter: return &field — address of the int at +0x98 | the owner class (stand-in O0090afb0); sibling of the :122 row on a different stand-in, so the two rows cannot be merged into one identified class. (Ledger symbol blank — form defect only.) |
| ledger-G025.tsv | 124 | 0090afc0 | OWNER-UNKNOWN | getter: return &field — address of the int at +0xa0 | the owner class (stand-in O0090afc0). (Ledger symbol blank — form defect only.) |
| ledger-S021.tsv | 362 | 00ab3dc0 | OWNER-UNKNOWN | getter: return (int)(unsigned short at +0x48) | the owner class (stand-in S_00ab3dc0): all 14 call sites are in the named unit shadowscenenode.cpp (SceneCull and light-handling functions), which pins the subsystem but not the class. |
| ledger-S021.tsv | 415 | 00ab6b20 | RELEASABLE | getter: return *(float*)(this+0x24) | none — ICF-folded across 3 vtables (slots 4, 36); body, offset and placements enumerated. |
| ledger-S023.tsv | 150 | 00bc8610 | RELEASABLE | getter: return *(int*)(this+0x154) | none — ICF-folded across 2 vtables (slots 9, 17); body, offset and placements enumerated. |
| ledger-G349.tsv | 328 | 009b0620 | OWNER-UNKNOWN | twin getter: return the int field `value` of the base stand-in | the owner class: canon's F3Twin_009b0620 derives from FnvCpu_FUN_00d46ef0_CpuObject, an FNV placeholder; callers are Havok class-reflection functions (CollectClassDefinitions, hkOstream writer), which pin the subsystem only. The twin at 0x006b8970 is the same stand-in. |
| ledger-G349.tsv | 371 | 009e5240 | OWNER-UNKNOWN | twin function, fastcall with explicit self: return *(float*)(self+0x14) | the class of the self object; callers are Havok hinge/shape/world functions but no class is named. The twin at 0x0044f5c0 is the same body in free-function form. |
| ledger-G351.tsv | 119 | 00a6abc0 | OWNER-UNKNOWN | twin getter: return *(int*)(this+0x9c) | the owner class (stand-in family FUN_00de4910_cls): the sole call site is WriteShape in hkdisplayserializeostream.cpp operating on a Shape parameter — context pins a Havok shape, not a class. |
| ledger-S002.tsv | 70 | 00422880 | OWNER-UNKNOWN | getter: return (int)(unsigned short at +0x0e) | the owner class (stand-in S_00422880). |
| ledger-S002.tsv | 100 | 00423bd0 | RELEASABLE | stub: return 28 (short) | none — free constant function in a known file. |
| ledger-S002.tsv | 462 | 004343d0 | OWNER-UNKNOWN | getter: return *(int*)(this+0xb8) | the owner class (stand-in FUN_004343d0_cls). |
| ledger-S002.tsv | 576 | 0043c5f0 | OWNER-UNKNOWN | getter (const): return *(unsigned int*)(this+0x174) | the owner class (stand-in FUN_0043c5f0_Owner). |
| ledger-G011.tsv | 244 | 004750a0 | OWNER-UNKNOWN | getter: return (int)(short at +0x00) | the owner class (stand-in S_004750a0). |
| ledger-G011.tsv | 245 | 004750b0 | OWNER-UNKNOWN | getter: return (int)(short at +0x02) | the owner class (stand-in S_004750b0). |
| ledger-S004.tsv | 579 | 004bc700 | OWNER-UNKNOWN | getter: return (int)(byte at +0x11d) | the owner class (stand-in Stub004bc700, a full unk layout). |
| ledger-S004.tsv | 580 | 004bc710 | OWNER-UNKNOWN | getter: return (int)(unsigned char at +0x101) | the owner class (canon stand-in literally named `StandIn`). |
| ledger-S005.tsv | 191 | 004d2b10 | OWNER-UNKNOWN | getter: return (int)(unsigned char at +0x1c) | the owner class (stand-in S_004d2b10). |
| ledger-S005.tsv | 252 | 004d3f10 | OWNER-UNKNOWN | getter (const): return (unsigned char at +0xd0) | the owner class (stand-in FUN_004d3f10_Owner). |
| ledger-S005.tsv | 286 | 004d5110 | OWNER-UNKNOWN | getter: return *(int*)(this+0xd4) | the owner class (stand-in FUN_004d5110_Obj). |
| ledger-S007.tsv | 32 | 00501200 | OWNER-UNKNOWN | getter: return *(int*)(this+0x70) | the owner class (stand-in S_00501200). |
| ledger-S009.tsv | 40 | 005429f0 | OWNER-UNKNOWN | getter: return &m — address of the int at +0x34 | the owner class (stand-in S_005429f0). |
| ledger-S009.tsv | 262 | 0054b770 | OWNER-UNKNOWN | getter: return (int)(short at +0x10) | the owner class (stand-in S_0054b770). |
| ledger-S009.tsv | 263 | 0054b780 | RELEASABLE | identity function: return (unsigned int)(unsigned char)arg | none — free function in a known file; computation complete (a widening identity, typical of a folded conversion stub). |
| ledger-S009.tsv | 281 | 0054bd60 | OWNER-UNKNOWN | getter: return *(char*)(this+0x28) | the owner class (stand-in S_0054bd60). |
| ledger-S009.tsv | 289 | 0054bef0 | OWNER-UNKNOWN | getter: return (int)(unsigned char at +0x10) | the owner class (stand-in S_0054bef0). |
| ledger-S009.tsv | 534 | 0055c780 | OWNER-UNKNOWN | getter: return (int)(unsigned char at +0x60) | the owner class (stand-in S_0055c780). |
| ledger-S011.tsv | 25 | 00581a50 | RELEASABLE | identity function: return p0 (float) | none — free function in a known file. |
| ledger-S011.tsv | 41 | 00582630 | RELEASABLE | conversion stub: return (float)p1 | none — free function in a known file. |
| ledger-S012.tsv | 238 | 005acce0 | OWNER-UNKNOWN | getter: return (int)(signed char at +0x00) — a state code compared against 0/2/... at call sites | the owner class: canon models the receiver under several different stand-ins (Process5a55b0, Location, S_005acce0) inside AI-process code; no single real class is determined. |
| ledger-S012.tsv | 266 | 005ad6b0 | OWNER-UNKNOWN | getter: return (int)(unsigned char at +0x00) — a type-tag byte read as `etype` at call sites | the owner class: canon models the receiver under several stand-ins (Sub51, TargetData, Item, S_005ad6b0) across process code; the byte's offset (0) is certain, the class is not. |
| ledger-S012.tsv | 412 | 005b8e30 | OWNER-UNKNOWN | getter (const): return *(unsigned int*)(this+0xfc) | the owner class (stand-in FieldOwner005b8e30). |
| ledger-S013.tsv | 640 | 0061e7a0 | OWNER-UNKNOWN | getter: return *(char*)(this+0x21) | the owner class (stand-in S_0061e7a0). |
| ledger-S016.tsv | 230 | 006ce2b0 | OWNER-UNKNOWN | getter: return *(unsigned char*)(this+0x248) | the owner class (stand-in Owner6ce2b0). |
| ledger-S017.tsv | 364 | 006f50b0 | RELEASABLE | passthrough: return b (the float argument, unchanged) | none — free function in a known file. |
| ledger-G031.tsv | 264 | 00a4c6e0 | RELEASABLE | identity function: return p0 (int) | none — free function in a known file (Havok serialize area of f3blk_00a40000). |
| ledger-S022.tsv | 312 | 00bb45c0 | FIELD-ONLY | getter: return (int)(char at +0x3c) — used at call sites as an enable flag (`mgr->FUN() && level >= ...`) | only the meaning of the +0x3c flag byte. The owner object IS pinned: every call site calls it on the one SpeedTree branch-manager singleton (global DAT_011782bc, the same object canon's BranchManager struct describes), so the port-side home is determined. |
| ledger-S024.tsv | 149 | 00be7480 | OWNER-UNKNOWN | getter: return *(int*)(this+0x14278) | the owner class (stand-in S with a 0x14278-byte body — a large SpeedTree-side object; canon gives no real class). |
| ledger-S024.tsv | 170 | 00be81b0 | OWNER-UNKNOWN | getter: return *(int*)(this+0x1b08) | the owner class (stand-in S). |
| ledger-G349.tsv | 364 | 009e27e0 | OWNER-UNKNOWN | twin getter: return the float field `value` of the base stand-in | the owner class: F3Twin_009e27e0 derives from FnvCpu_FUN_00d54d70_CpuObject, an FNV placeholder; the twin at 0x0046c1f0 is the same stand-in. |
| ledger-G349.tsv | 400 | 00a811f0 | OWNER-UNKNOWN | twin getter: return the int field `value` of the base stand-in | the owner class: F3Twin_00a811f0 derives from FnvCpu_FUN_00d46ef0_CpuObject, an FNV placeholder; the twin at 0x006b8970 is the same stand-in. |
## 平易なまとめ（146行の保留の正体）
オーナーの疑問「逆コンパイルしたなら、置き場所も分かるのでは」への答えは、行によって違った。

1. **約4割（61行）は、置き場所の問題がそもそも存在しない行だった。** 自由関数（クラスに属さない関数）は「どのクラスか」を問うこと自体が無意味で、本体も触るグローバルもアドレスで確定している。また、リンカが同一の小さな本体を1つに折り畳んで何十〜何千ものクラスで共有した行（ICF）は、「もともとどのクラスの関数だったか」という事実自体がバイナリの中に存在しない。本体と、実際に使われている全クラス・全スロットは分かっている。この61行は今の基準でも下書きに回せる。
2. **半分強（83行）は、本体は読めるが入れ物が仮名の行だった。** 原典（逆コンパイル側）は、所有クラスが分からない関数を `O_0076b3f0` のような仮の構造体に置いて、本体（例：+0x154 の int を書く）とオフセットだけを正確に記録している。呼び出し元や近くの関数から候補は絞れても、実在の1クラスには確定できない。移植側は実在クラスのモデルに沿って組むので、この「対応づけの証明」ができないことが保留の理由になっている。計算が分からないのではない。
3. **2行だけは、置き場所まで分かっていて、フィールドの意味だけが不明だった。**

つまり146行の保留は「逆コンパイルで読めなかった行」ではなく、全行とも本体は読めている。残っているのは (a) 問うこと自体が無意味だった61行と、(b) 仮名の入れ物を実在クラスに対応づける証明ができない83行と、(c) フィールドの意味だけが残る2行である。(a) は解放できる。(b) をどう扱うか——原典と同じく仮名の受け皿で下書きを書くことを認めるか、実在クラスへの対応づけが証明できるまで待つか——は証拠グレードの判断であり、本レーンでは決めていない。

## 付記
- 台帳シンボル欄が空欄の5行（G025:122/123/124/148/149）は形式欠陥のみで、同定保留の原因ではない（従来の監査どおり）。
- twin（@f3twin）行6件は、双子先のアドレスも同じ仮名一家だったため、同定の追加証拠にはならなかった。
- 本レーンは台帳 TSV・原典・移植コードのいずれも変更していない。
