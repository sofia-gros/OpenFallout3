# S2-NEXTWAVE-B022-DRAFT — STATUS（完了）

- レーン: S2-NEXTWAVE-B022-DRAFT（下書き最大化モード、RA なし・PASS 自己認証なし）
- 作業クローン: ~/workspace/openfallout3/vm-drafts/b022、branch nextwave-b022-draft
- コミット: ade23aa（ローカルのみ、push なし）。ベース da77641。
- scratch: ~/workspace/openfallout3/step2-scratch-nextwave-b022/（rows.json／traces.txt／rowtable.md）。プライベート target dir は削除済み。

## 集計（キュー 79 行）
- 下書き着地: 72 行（実装 59／部分＝中核計算＋名前つきシーム 13）
- 保留: 6 行（ledger-G040、small_11060551_00.cpp 全行 HELD）
- 除外: 1 行（ledger-G007.tsv:149 = GEN-CLEAR、GEN レーン所有・生成確認済み）
- 束外として記録のみ: ledger-G326.tsv:11（データ差異行、DATALAYOUT 所有）

## テスト
- スコープ: cargo test -p fo3_render -p fo3_gamebryo_core -p fo3_navigation -p fo3_physics --lib b022（flock + CARGO_BUILD_JOBS=2 + scratch 内プライベート CARGO_TARGET_DIR）
- 結果: **67 passed / 0 failed**（fo3_render 17、fo3_gamebryo_core 16、fo3_navigation 5、fo3_physics 29。全て新規 B022 テスト）
- 触ったファイル（b022_*）の警告: 0

## 行別表（下書き 72 行）
| 台帳:行 | VA | 原典シグネチャ（台帳） | 状態 |
|---|---|---|---|
| ledger-G007.tsv:138 | 00b02b90 | void FUN_00b803b0(Camera_00b803b0* pkCamera)  | 実装 |
| ledger-G007.tsv:139 | 00b02db0 | void BSShaderBloodSplatter::FUN_00b805d0(unsigned int pass)  | 実装 |
| ledger-G007.tsv:143 | 00b032c0 | void FUN_00b80b30_cls::InitPassItems(FUN_00b80b30_arg* apArg)  | 実装 |
| ledger-G007.tsv:144 | 00b033b0 | void BloodShader::ApplyBloodShader(RenderInput* input)  | 実装 |
| ledger-G007.tsv:145 | 00b034c0 | BSShaderBloodSplatter::BSShaderBloodSplatter() : BSShader()  | 実装 |
| ledger-G007.tsv:164 | 00af2420 | BSShaderProperty__RenderPassArray* RenderProperty::BuildRenderPassList(NiGeometr | 実装 |
| ledger-G007.tsv:166 | 00af2ac0 | void B6FC20Object::SaveToStream(B6FC20Stream& kStream)  | 実装 |
| ledger-G007.tsv:170 | 00af2d90 | bool S00b700d0_Shader::ApplyAlphaProperty(S00b700d0_Geom* geom)  | 実装 |
| ledger-G007.tsv:186 | 00af34e0 | void UpdateWaterTint(unsigned int uiIndex, WaterStub* apWater, float fScale)  | 実装 |
| ledger-G007.tsv:187 | 00af3df0 | void fnv_00b71130::SetLightColor(unsigned int uiLightIndex, LProp* pLightProp, f | 実装 |
| ledger-G007.tsv:200 | 00b61670 | void fnv_00bdf3e0::Bdf3e0_cls::FUN_00bdf3e0(int a0, int a1, unsigned short* apCo | 実装 |
| ledger-G008.tsv:35 | 00adf130 | FUN_00b60f50* FUN_00b60f50_Create()  | 実装 |
| ledger-G008.tsv:36 | 00adf1a0 | void Holder::ReadStringFromStream(NiStream& stream)  | 実装 |
| ledger-G008.tsv:37 | 00adf1f0 | ArrayHolder* __cdecl GetArrayHolder()  | 実装 |
| ledger-G008.tsv:38 | 00adf940 | void PointerMap::FUN_00b61010(const char* key, MapPointer value)  | 実装 |
| ledger-G008.tsv:41 | 00ae0e70 | unsigned short __cdecl GetOrCreateGrassGroup(IntegerDataBlock* apGrassParam, int | 実装 |
| ledger-G008.tsv:42 | 00ae1080 | void __cdecl PopulateGrassInstances(void* apKey, int aiCellX, int aiCellY, NiNod | 実装 |
| ledger-G011.tsv:27 | 00442e50 | unsigned int __stdcall FUN_00442e50(Holder h)  | 実装 |
| ledger-G011.tsv:28 | 00446ec0 | TESFile* TESFile::FUN_00446ec0(unsigned int index)  | 実装 |
| ledger-G011.tsv:29 | 00447390 | bool Owner447390::FUN_00447390()  | 実装 |
| ledger-G011.tsv:34 | 0044f140 | void FUN_0044f520::FUN_0044f140()  | 実装 |
| ledger-G011.tsv:45 | 0045c010 | float __cdecl FUN_0045c010(int param_1)  | 実装 |
| ledger-G011.tsv:47 | 0045f320 | void Owner45f320::FUN_0045f320(Arg45f320* a)  | 部分（中核着地＋シーム）— トレースが関数途中で終了（残部は名前つきシーム） |
| ledger-G013.tsv:103 | 005c6320 | bool SearchC::FUN_005c6320(QueryC* query,OutputC* output)  | 部分（中核着地＋シーム）— 候補内部展開はシーム |
| ledger-G013.tsv:111 | 005c89c0 | void Owner108::FUN_005c89c0()  | 実装 |
| ledger-G013.tsv:112 | 005c8b90 | void AE8DE0_Class::FUN_005c8b90(AE8DE0_Record* a1, int a2, NiObjPtr a3)  | 実装 |
| ledger-G013.tsv:211 | 005d25a0 | bool PathSmootherPOVSearch::FUN_005d25a0(const NavMeshEdgePoint& origin, const N | 実装 |
| ledger-G013.tsv:217 | 005d31c0 | bool PathSmootherPOVSearch::FUN_005d31c0(const NavMeshEdgePoint& edge, Sphere& s | 実装 |
| ledger-G013.tsv:299 | 005dbc20 | int AStarSearch::FUN_005dbc20(unsigned int nKey, float fWeight, AStarNode*& rNod | 実装 |
| ledger-G022.tsv:44 | 007e3ac0 | float S7e3_UpdateHandler::FUN_007e3ac0(float dt, float* mult)  | 部分（中核着地＋シーム）— パススケール解決はシーム |
| ledger-G022.tsv:215 | 007f1040 | void Cls_007f1040::FUN_007f1040()  | 実装 |
| ledger-G022.tsv:272 | 007f9370 | FUN_007f9370::FUN_007f9370() : m84(0), m88(0), m8c(0), m90(0), m94(0), m95(0)  | 実装 |
| ledger-G022.tsv:281 | 007f97c0 | FUN_007f97c0::FUN_007f97c0()  | 実装 |
| ledger-G022.tsv:282 | 007f9830 | FUN_007f9830::FUN_007f9830() : m4(0), m5(0), m8(0), m84c(0) | 実装 |
| ledger-G022.tsv:288 | 007f9990 | static __declspec(noinline) unsigned int FUN_007f9990(unsigned int value)  | 実装 |
| ledger-G026.tsv:377 | 00925b30 | Body::FUN_00925b30(const hkVector4& pos) | 実装 |
| ledger-G026.tsv:379 | 00931eb0 | hkpAabbUtil::FUN_00931eb0(const hkMotionState* motionState, OffsetAabbInput& inp | 実装 |
| ledger-G026.tsv:380 | 00939390 | FUN_00939390(hkVariant& oldObject, hkVariant& newObject, hkObjectUpdateTracker&) | 部分（中核着地＋シーム）— メンバアクセサはシーム |
| ledger-G026.tsv:381 | 0093a410 | FUN_0093a410(hkVariant& oldObj, hkVariant& newObj, hkObjectUpdateTracker& tracke | 部分（中核着地＋シーム）— メンバアクセサはシーム |
| ledger-G026.tsv:382 | 0093acb0 | FUN_0093acb0(hkVariant& oldObj, hkVariant& newObj, hkObjectUpdateTracker&) | 部分（中核着地＋シーム）— メンバアクセサはシーム |
| ledger-G026.tsv:383 | 0093cb50 | FUN_0093cb50(Variant& oldObj, Variant& newObj, Tracker& tracker) | 実装 |
| ledger-G030.tsv:242 | 009ea460 | static hkSphere FUN_009ea460(const hkVector4& p0, const hkVector4& p1, hkReal ex | 実装 |
| ledger-G030.tsv:243 | 009eb8c0 | bool FUN_009eb8c0(const hkVecArray& points, hkVector4& halfExtents, hkTransform& | 実装 |
| ledger-G030.tsv:244 | 009ed8b0 | hkVector4* hkpTransformShape::FUN_009ed8b0(hkVector4* out) const  | 実装 |
| ledger-G030.tsv:245 | 009f7fb0 | static void FUN_009f7fb0(const hkTransform& a, const hkTransform& b, hkTransform | 実装 |
| ledger-G030.tsv:246 | 009f9eb0 | static __declspec(noinline) int FUN_009f9eb0(const S009f9eb0_Atom* pAtom, const  | 実装 |
| ledger-G030.tsv:247 | 009fa490 | static hkResult FUN_009fa490(const hkpConeLimitConstraintAtom& atom, const hkpCo | 実装 |
| ledger-G040.tsv:366 | 0076ceb0 | void FUN_0076ceb0(char c)  | 実装 |
| ledger-G040.tsv:384 | 009b7e50 | void FUN_009b7e50(char c)  | 実装 |
| ledger-G040.tsv:391 | 00b2adb0 | void FUN_00b2adb0(char c)  | 実装 |
| ledger-G040.tsv:394 | 00ba1460 | void FUN_00ba1460(char c)  | 実装 |
| ledger-G040.tsv:395 | 00ba1930 | void FUN_00ba1930(char c)  | 実装 |
| ledger-G040.tsv:399 | 00bc85d0 | void FUN_00bc85d0(char c)  | 実装 |
| ledger-G326.tsv:6 | 00a6fa50 | void hkSetE3A5::CollectSlotValues(int range, int slot, hkArrayE3A5<int>& out)  | 実装 |
| ledger-G326.tsv:7 | 00a6fae0 | FnMapper* __cdecl BuildPoweredChainMapper(FnFlags flags, hkArray<int>* linkIds,  | 部分（中核着地＋シーム）— find/build/clone はシーム |
| ledger-G326.tsv:19 | 00e3a3d0 | marker @fnv 0x00e3a3d0  | 実装 |
| ledger-G326.tsv:20 | 00e3a4d0 | marker @fnv 0x00e3a4d0  | 実装 |
| ledger-G326.tsv:21 | 00e3ad80 | marker @fnv 0x00e3ad80  | 実装 |
| ledger-G339.tsv:6 | 00e463b0 | marker @fnv 0x00e463b0  | 実装 |
| ledger-G339.tsv:7 | 00e464e0 | marker @fnv 0x00e464e0  | 実装 |
| ledger-G339.tsv:9 | 00e466a0 | marker @fnv 0x00e466a0  | 実装 |
| ledger-G339.tsv:10 | 00e466e0 | marker @fnv 0x00e466e0  | 実装 |
| ledger-G339.tsv:11 | 00e46750 | marker @fnv 0x00e46750  | 実装 |
| ledger-G348.tsv:181 | 008fa8d0 | void __cdecl FUN_00c88a40(bool create, Filter filter, SceneNode* first, SceneNod | 部分（中核着地＋シーム）— 解決／コントローラはシーム |
| ledger-G348.tsv:182 | 009152c0 | void KeyData::FUN_00c9bbb0(StrArr* strings)  | 部分（中核着地＋シーム）— 書式文字列はシーム |
| ledger-G348.tsv:183 | 009158c0 | void __cdecl FUN_00c9b670(NiAVObject* argument, const NiPoint3& velocity, unsign | 部分（中核着地＋シーム）— 解決系はシーム |
| ledger-G348.tsv:375 | 00c803a0 | marker @fnv 0x00c803a0  | 実装 |
| ledger-G348.tsv:376 | 00c806b0 | marker @fnv 0x00c806b0  | 実装 |
| ledger-G350.tsv:205 | 00a578b0 | int __cdecl FUN_00dd6c10(VecArr_00dd6c10* vectors, int* first, int* second, Plan | 部分（中核着地＋シーム）— 訪問集合＋平面フィットはシーム |
| ledger-G350.tsv:346 | 00dd1f00 | marker @fnv 0x00dd1f00  | 実装 |
| ledger-G350.tsv:347 | 00dd62e0 | marker @fnv 0x00dd62e0  | 実装 |
| ledger-G350.tsv:348 | 00dd68d0 | marker @fnv 0x00dd68d0  | 実装 |
| ledger-G350.tsv:349 | 00dd6a10 | marker @fnv 0x00dd6a10  | 部分（中核着地＋シーム）— 近傍探索はシーム |
| ledger-G351.tsv:406 | 00a924d0 | void FUN_00e5cfe0(int a1, int a2, int a3, float a4, int a5)  | 実装 |
| ledger-G351.tsv:1511 | 00e52320 | marker @fnv 0x00e52320  | 部分（中核着地＋シーム）— SSE rsqrt 近似を精密 sqrt で代替（コード内注記） |
| ledger-G351.tsv:1512 | 00e526f0 | marker @fnv 0x00e526f0  | 実装 |
| ledger-G351.tsv:1513 | 00e52920 | marker @fnv 0x00e52920  | 実装 |
| ledger-G351.tsv:1514 | 00e52c30 | marker @fnv 0x00e52c30  | 実装 |

## 保留 6 行
| 台帳:行 | VA | ファイル | 理由 |
|---|---|---|---|
| ledger-G040.tsv:366 | 0076ceb0 | src/f3twins/small_11060551_00.cpp | 保留 — typefamily 台帳で HELD（SET-ARGSTORE）、ファイル全体が保留指定 |
| ledger-G040.tsv:384 | 009b7e50 | src/f3twins/small_11060551_00.cpp | 保留 — 同上 |
| ledger-G040.tsv:391 | 00b2adb0 | src/f3twins/small_11060551_00.cpp | 保留 — 同上 |
| ledger-G040.tsv:394 | 00ba1460 | src/f3twins/small_11060551_00.cpp | 保留 — 同上 |
| ledger-G040.tsv:395 | 00ba1930 | src/f3twins/small_11060551_00.cpp | 保留 — 同上 |
| ledger-G040.tsv:399 | 00bc85d0 | src/f3twins/small_11060551_00.cpp | 保留 — 同上 |

## 除外
- ledger-G007.tsv:149（VA 00b038a0、bsshaderbloodsplatter.cpp）: GEN-CLEAR。step2-scratch-typefamily-gen/genclear.json に存在し GEN レーンで生成・確認済みのため本レーンでは下書きしない。
- ledger-G326.tsv:11: データ差異行（ファイルスコープデータ）。バンドルのキュー行ではなく DATALAYOUT 所有として記録のみ。
