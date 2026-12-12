#!/usr/bin/env python3
"""Generate the integrated slots.rs for the fo3_entry crate.

Signatures are copied verbatim from wiring-entry/src/slots.rs (the entry
lane's interface); only the bodies are implemented here:

- FFI slots forward to the retained canon image via fo3_retain::call with
  the calling convention determined from (in priority order) the real
  binary (call-site / ret evidence), the mangled-name decode in
  wiring_table.tsv / canon_functions.tsv.
- Inline slots reproduce, in Rust, canon functions that the original
  compiler inlined into WinMain (no standalone body exists at the VA;
  the VA in the decompiled name may belong to an unrelated function).
- Named slots reproduce the decompiled inline helpers (field writes,
  vtable calls, cell reads) whose VAs the entry lane left undetermined.
"""
import re
import sys

SRC = '/home/hatch/workspace/openfallout3/machine-verify/wiring-entry/src/slots.rs'

CDECL = set("""00405170 004302c0 00432f70 004340c0 004340e0 0043b7a0 0044f4b0 0046b690
0046b710 004766a0 00476920 004792a0 0048f980 0048f9b0 0048fb40 0048fee0 00491390
00491a90 00491e00 004c0cc0 0056a290 0056ca20 0058ee80 0058ef20 0059b5f0 005cc010
005cc090 005e9ad0 005f1140 00619140 00619c40 0061ab60 0061abe0 0061aef0 0061cfd0
0069d7d0 006beb00 006c3990 006c41f0 006e2360 006e2570 006e4010 006e4170 006e4be0
006e4c30 006e4e40 006e4fd0 006e5720 006e7db0 006ecb50 007a91b0 007f92a0 00829290
00829880 0084c0d0 0089f850 0089f910 00aa5d90 00aa5dc0 00aa5df0 00aa5e20 00aa5e70
00aa65e0 00ab5c60 00ab5ca0 00b458d0 00b458f0 00bc8600 00bccee0 00bce1f0 00bfc3f0
00bfc650 00619e50 00657ab0 00657f40 006be8e0 006be910 00c007fc 00c00fcc 00c16105
00c160ab 00c0c362 00c16008 00c1270e 00c15ed3 00c15e1a 00c15ba7 00c06999 00c15b4a""".split())

THISCALL = set("""00431ba0 00435fb0 0043bbe0 0043cd60 00539fa0 00539ff0 005e31d0
005e9a60 00609220 00609300 00617ca0 006bd950 006e4240 006e49d0 006e8670 006e8740
006e9720 006e9ba0 006eb0c0 006eb130 006eb1a0 006edbe0 006ef260 006ef370 007241b0
00724a80 00772750 0078cf20 007f9d50 007facb0 007fb230 00aa4b30 00af0de0 00bc7cc0
00bc8140 00469ae0 006e8340 0069e430 00ae6ee0 00bcf970 00bcf990 00bcfe20
00bce5f0""".split())

STDCALL = set("""007f376a""".split())

SPECIAL = {'006e80e0', '007f9140', '00c24b70', '00c24b70_free', '006a0250', '006e3e40'}

INLINE = set("""00403df0 00408d60 00404eb0 00404ee0 00404f00 00404f70 00416870
0044ddc0 0044edb0 00451530 00460140 004a0370 004a03c0 004e2190 005dc960 00678ce0
006815c0 0086ba10 0086ba90 008d6f30 008d8520""".split())

NAMED = set("""allocate86 player86 get_fieldac set_exit_callback set_callback
manager_stop set_loading clear_flag get_device test_cooperative_level get_string
set_running update_state86 clear_target delete_object""".split())

# ---------------------------------------------------------------------------
# Hand-written bodies for INLINE slots (keyed by VA) and NAMED slots.
# Raw-address helpers rd_u32/wr_u32/... and tag access are defined in the
# emitted file header.
# ---------------------------------------------------------------------------

INLINE_BODIES = {
    '00408d60': """    // Setting86::FUN_00408d60 (inline in canon): return &value.b = cell + 4.
    cell + 4""",
    '00403df0': """    // Setting86::FUN_00403df0 (inline in canon): return value.s = *(cell + 4).
    rd_u32(cell + 4)""",
    '00404eb0': """    // Context86::FUN_00404eb0 (inline in canon): previous = allocTag; allocTag = t.
    // The standalone function at 0x00404eb0 is NamedObj's setter (name collision).
    (this as *mut i32).write(tag_read());
    tag_write(a);""",
    '00404f00': """    // Context86::FUN_00404f00 (inline in canon): same body as FUN_00404eb0.
    (this as *mut i32).write(tag_read());
    tag_write(a);""",
    '00404f70': """    // Context86::FUN_00404f70 (inline in canon): allocTag = previous.
    tag_write((this as *const i32).read());""",
    '00404ee0': """    // Context86::FUN_00404ee0 (inline in canon): allocTag = previous.
    tag_write((this as *const i32).read());""",
    '00416870': """    // Point86::FUN_00416870 (inline in canon): x = a; y = b; z = c.
    (this as *mut f32).write(x);
    ((this + 4) as *mut f32).write(y);
    ((this + 8) as *mut f32).write(z);""",
    '0044ddc0': """    // Receiver86::FUN_0044ddc0 (inline in canon): return field08.
    rd_i32(this + 0x08)""",
    '0044edb0': """    // Receiver86::FUN_0044edb0 (inline in canon): return field10.
    rd_u32(this + 0x10)""",
    '00451530': """    // Receiver86::FUN_00451530 (inline in canon): return byte51 || byte52.
    ((rd_u8(this + 0x51) != 0) || (rd_u8(this + 0x52) != 0)) as i32""",
    '00460140': """    // Receiver86::FUN_00460140 (inline in canon): return this.
    this""",
    '004a0370': """    // Render86::FUN_004a0370 (inline in canon): EnterCriticalSection(&critical).
    // critical is at +0x80 (binary: mov ecx,[0x108f048]; add ecx,0x80; push; call IAT).
    // The standalone function at 0x004a0370 is StringSource212's (name collision).
    EnterCriticalSection((this + 0x80) as *mut u8);""",
    '004a03c0': """    // Render86::FUN_004a03c0 (inline in canon): LeaveCriticalSection(&critical).
    LeaveCriticalSection((this + 0x80) as *mut u8);""",
    '004e2190': """    // Receiver86::FUN_004e2190 (inline in canon): return field88.
    rd_u32(this + 0x88)""",
    '005dc960': """    // Receiver86::FUN_005dc960 (inline in canon): return byte01.
    // (No standalone entry: the address lies inside FUN_005dc8d0.)
    rd_u8(this + 0x01) as i32""",
    '00678ce0': """    // Receiver86::FUN_00678ce0 (inline in canon): return byte02.
    rd_u8(this + 0x02) as i32""",
    '006815c0': """    // Receiver86::FUN_006815c0 (inline in canon): return &field0c.
    this + 0x0c""",
    '0086ba10': """    // Render86::FUN_0086ba10 (inline in canon):
    // if (state == 0 && ResetBegin()) state = 2;  state at +0x200,
    // ResetBegin is vtable byte offset 0x17c (v<hex> naming in canon source).
    if rd_i32(this + 0x200) == 0 && vcall_bool(this, 0x17c) {
        wr_i32(this + 0x200, 2);
    }""",
    '0086ba90': """    // Render86::FUN_0086ba90 (inline in canon):
    // if (state == 2 && ResetEnd()) state = 0;  ResetEnd vtable byte offset 0x180.
    if rd_i32(this + 0x200) == 2 && vcall_bool(this, 0x180) {
        wr_i32(this + 0x200, 0);
    }""",
    '008d6f30': """    // Receiver86::FUN_008d6f30 (inline in canon): return field3c.
    rd_i32(this + 0x3c)""",
    '008d8520': """    // Receiver86::FUN_008d8520 (inline in canon): return field68.
    rd_u32(this + 0x68)""",
}

NAMED_BODIES = {
    'allocate86': """    // Canon Allocate86 (inline): DAT_01090a78.FUN_0086b930(n)
    // (memory-manager method, thiscall; binary: mov ecx, 0x1090a78; call 0x86b930).
    type F = extern "thiscall" fn(u32, u32) -> u32;
    fo3_retain::call::<F>(0x0086b930)(g::CELL_EMB_01090A78, bytes)""",
    'player86': """    // Canon Player86 (inline): return DAT_0107a224.
    g::ptr_cell(0x0107_a224)""",
    'get_fieldac': """    // Receiver86::GetFieldac (inline in canon): return fieldac (+0xac).
    rd_u32(this + 0xac)""",
    'set_exit_callback': """    // Receiver86::SetExitCallback (inline in canon): field84 = f.
    // (Binary confirms: mov [eax+0x84], 0x6e5080 right after the getter call.)
    wr_u32(this + 0x84, f);""",
    'set_callback': """    // Receiver86::SetCallback (inline in canon): field04 = f.
    // (Binary confirms: mov [eax+4], 0x6e4060.)
    wr_u32(this + 0x04, f);""",
    'manager_stop': """    // Manager86::Stop: virtual, vtable slot 2 (First/Second/Stop).
    if this != 0 {
        let vtbl = rd_u32(this);
        let f = rd_u32(vtbl + 8);
        type F = extern "thiscall" fn(u32);
        let fp: F = core::mem::transmute(f as usize);
        fp(this);
    }""",
    'set_loading': """    // Receiver86::SetLoading (inline in canon): loading1c = 1.
    wr_u8(this + 0x1c, 1);""",
    'clear_flag': """    // Receiver86::ClearFlag (inline in canon): field244 &= ~1.
    let v = rd_u32(this + 0x244);
    wr_u32(this + 0x244, v & !1);""",
    'get_device': """    // Render86::GetDevice (inline in canon): return device (+0x288,
    // the field after unk284 in the canon layout).
    rd_u32(this + 0x288)""",
    'test_cooperative_level': """    // Device86::TestCooperativeLevel: COM vtable slot 3, __stdcall
    // (canon struct Device86 declares the vtable in this order).
    let vtbl = rd_u32(this);
    let f = rd_u32(vtbl + 12);
    type F = extern "system" fn(u32) -> i32;
    let fp: F = core::mem::transmute(f as usize);
    fp(this)""",
    'get_string': """    // Receiver86::GetString (inline in canon): return &field04.
    this + 4""",
    'set_running': """    // Receiver86::SetRunning (inline in canon): running04 = (b != 0),
    // a byte at +4 (binary confirms: mov byte ptr [eax+4], 1).
    wr_u8(this + 4, (v != 0) as u8);""",
    'update_state86': """    // Canon UpdateState86 (inline): if (*(p+0x5c) == 1 || == 2) *(p+0x5c) = 3.
    let p = a as u32;
    let v = rd_i32(p + 0x5c);
    if v == 1 || v == 2 {
        wr_i32(p + 0x5c, 3);
    }""",
    'clear_target': """    // Canon ClearTarget (forceinline): if (p) { p->DecRefCount(); p = 0; }
    // DecRefCount (forceinline): if (!InterlockedDecrement(&references))
    // DeleteThis() (vtable slot 1); references is the field at +4.
    // Note: canon also zeroes the caller's cell; the entry interface passes
    // only the value, so the zeroing of the cell is not reproduced here.
    if target != 0 {
        if InterlockedDecrement((target + 4) as *mut i32) == 0 {
            let vtbl = rd_u32(target);
            let f = rd_u32(vtbl + 4);
            type F = extern "thiscall" fn(u32);
            let fp: F = core::mem::transmute(f as usize);
            fp(target);
        }
    }""",
    'delete_object': """    // Canon `delete` on these objects is a per-class destructor plus the
    // memory-manager free (FUN_00439300 / FUN_00617cf0 / FUN_006e8870 /
    // FUN_00bc7960, then FUN_0086ba60 on DAT_01090a78 — all present as
    // direct calls in the real WinMain). The entry interface does not say
    // which class `this` is, so no destructor is selected here; the calls
    // sit on the shutdown path only. Recorded as an integration deviation.
    let _ = this;""",
}

HEADER = '''//! 入口（0x006ee300）と CRT 前段が呼ぶ正典関数のディスパッチ接口——統合版。
//!
//! 署名は入口レーンの slots.rs をそのまま写した。本体は統合レーン
//! （integration3）が実装した:
//! - FFI スロット: 保持イメージへの呼出。呼出規約は実バイナリの
//!   呼出側・ret 形態と mangled 名復号（wiring_table.tsv /
//!   canon_functions.tsv）から確定した。バイナリと表が食い違う場合は
//!   バイナリを正とした（00bce5f0 と 006a0250 は表の stdcall を
//!   バイナリの ECX 設定から thiscall へ訂正）。
//! - inline スロット: 原典コンパイラが WinMain へ inline 展開した関数。
//!   実体は正典ソースの inline 本体を Rust で再現した（VA に実在する
//!   同名関数は別物の場合がある: 00404eb0、004a0370）。
//! - 名前付きスロット: 正典の inline ヘルパ（フィールド書き・vtable
//!   呼出・セル読み）を再現した。
//!
//! 前提: 保持イメージは正典優先ベース 0x00400000 に配置されている
//! （VA と実アドレスが一致する）。fo3_main がこれを保証する。

#![allow(non_snake_case, dead_code, unused_variables)]

use crate::globals as g;

// ---------------------------------------------------------------------------
// 内部ヘルパ（アドレスは実アドレス = 正典 VA）
// ---------------------------------------------------------------------------

#[inline]
unsafe fn rd_u32(a: u32) -> u32 {
    (a as *const u32).read_unaligned()
}
#[inline]
unsafe fn wr_u32(a: u32, v: u32) {
    (a as *mut u32).write_unaligned(v);
}
#[inline]
unsafe fn rd_i32(a: u32) -> i32 {
    rd_u32(a) as i32
}
#[inline]
unsafe fn wr_i32(a: u32, v: i32) {
    wr_u32(a, v as u32);
}
#[inline]
unsafe fn rd_u8(a: u32) -> u8 {
    (a as *const u8).read()
}
#[inline]
unsafe fn wr_u8(a: u32, v: u8) {
    (a as *mut u8).write(v);
}

/// allocTag セル: TLS86 構造体（正典 VA 0x0117c000）の +0x298。
/// 根拠: 正典構造体の末尾フィールド（unk294 の次）＋実バイナリ
/// 0x006ee483 の `mov dword ptr [ebp + 0x298], 0x3b`。
/// 保持イメージの TLS テンプレート側コピーに対して読み書きする
/// （正典コード自身の TLS アクセスとは別系統である点に注意）。
const ALLOC_TAG_CELL: u32 = g::CELL_STRUCT_0117C000 + 0x298;

#[inline]
unsafe fn tag_read() -> i32 {
    g::read_u32(ALLOC_TAG_CELL) as i32
}
#[inline]
unsafe fn tag_write(v: i32) {
    g::write_u32(ALLOC_TAG_CELL, v as u32);
}

/// vtable の bool 戻りメソッド呼出（thiscall、引数なし）。
unsafe fn vcall_bool(this: u32, vtbl_off: u32) -> bool {
    let vtbl = rd_u32(this);
    let f = rd_u32(vtbl + vtbl_off);
    type F = extern "thiscall" fn(u32) -> u8;
    let fp: F = core::mem::transmute(f as usize);
    fp(this) != 0
}

#[link(name = "kernel32")]
extern "system" {
    fn InterlockedDecrement(addend: *mut i32) -> i32;
    fn EnterCriticalSection(critical_section: *mut u8);
    fn LeaveCriticalSection(critical_section: *mut u8);
}
'''

SIG_RE = re.compile(
    r"pub unsafe fn (\w+)\((.*?)\)\s*(?:->\s*([^\{]+?))?\s*\{", re.S)


def parse_slots(path):
    text = open(path).read()
    out = []
    for m in SIG_RE.finditer(text):
        name = m.group(1)
        params_s = ' '.join(m.group(2).split())
        ret = (m.group(3) or '').strip()
        params = []
        if params_s:
            # split top-level commas (no nested generics in these sigs
            # except *const crate::entry_winmain::Vec3f etc. — no commas)
            for p in params_s.split(','):
                p = p.strip()
                if not p:
                    continue
                pname, ptype = p.split(':', 1)
                params.append((pname.strip(), ptype.strip()))
        out.append({'name': name, 'params': params, 'ret': ret})
    return out


def ffi_body(va, abi, slot):
    ptypes = []
    pargs = []
    for pname, ptype in slot['params']:
        if ptype in ('u32', 'i32', 'u8'):
            ptypes.append(ptype)
            pargs.append(pname)
        elif ptype.startswith('*mut') or ptype.startswith('*const'):
            ptypes.append('u32')
            pargs.append(f'{pname} as u32')
        else:
            raise SystemExit(f'unmapped param type {ptype} in {slot["name"]}')
    ret = slot['ret'] or '()'
    fret = ret
    tail = ''
    if ret == '()':
        fret = '()'
    sig_ret = '' if ret == '()' else f' -> {ret}'
    body = []
    body.append(f'    fo3_retain::trace_slot(0x{va});')
    body.append(f'    type F = extern "{abi}" fn({", ".join(ptypes)}) -> {fret};')
    call = f'fo3_retain::call::<F>(0x{va})({", ".join(pargs)})'
    if ret == '()':
        body.append(f'    unsafe {{ {call} }}')
    else:
        body.append(f'    unsafe {{ {call} }}')
    return '\n'.join(body), sig_ret


def main():
    slots = parse_slots(SRC)
    seen = {}
    lines = [HEADER]
    problems = []
    for slot in slots:
        name = slot['name']
        params_s = ', '.join(f'{n}: {t}' for n, t in slot['params'])
        ret = slot['ret'] or '()'
        sig_ret = '' if ret == '()' else f' -> {ret}'
        if name.startswith('slot_'):
            key = name[5:]
            va = key.split('_')[0] if key.endswith('_free') else key
            if key in SPECIAL:
                disp = 'special'
            elif va in CDECL:
                disp = 'cdecl'
            elif va in THISCALL:
                disp = 'thiscall'
            elif va in STDCALL:
                disp = 'stdcall'
            elif va in INLINE:
                disp = 'inline'
            else:
                problems.append(f'{name}: no disposition')
                continue
            seen[key] = disp
            lines.append(f'/// 正典 0x{va}（{disp}）')
            lines.append(f'pub unsafe fn {name}({params_s}){sig_ret} {{')
            if disp in ('cdecl', 'thiscall', 'stdcall'):
                abi = {'cdecl': 'C', 'thiscall': 'thiscall',
                       'stdcall': 'system'}[disp]
                body, _ = ffi_body(va, abi, slot)
                lines.append(body)
            elif disp == 'inline':
                lines.append(f'    fo3_retain::trace_slot(0x{va});')
                lines.append(INLINE_BODIES[va])
            elif key == '006e80e0':
                lines.append('    fo3_retain::trace_slot(0x006e80e0);')
                lines.append('    // 正典は Point3 を値渡し（12 バイト）。3 ワードに分解して')
                lines.append('    // スタック配置を一致させる（cdecl、呼出側清掃）。')
                lines.append('    type F = extern "C" fn(u32, u32, u32) -> ();')
                lines.append('    unsafe { fo3_retain::call::<F>(0x006e80e0)(pos.x.to_bits(), pos.y.to_bits(), pos.z.to_bits()) }')
            elif key == '007f9140':
                lines.append('    fo3_retain::trace_slot(0x007f9140);')
                lines.append('    // 実体は自由関数ゲッタ（@@YAPAU...@XZ、引数なし）。')
                lines.append('    // 入口接口の this は正典でも使われない（呼出側で毎回')
                lines.append('    // ゲッタを取り直す形が正典の呼び方）。')
                lines.append('    type F = extern "C" fn() -> u32;')
                lines.append('    unsafe { fo3_retain::call::<F>(0x007f9140)() }')
            elif key == '00c24b70':
                lines.append('    fo3_retain::trace_slot(0x00c24b70);')
                lines.append('    type F = extern "thiscall" fn(u32) -> ();')
                lines.append('    unsafe { fo3_retain::call::<F>(0x00c24b70)(this) }')
            elif key == '00c24b70_free':
                lines.append('    fo3_retain::trace_slot(0x00c24b70);')
                lines.append('    // 正典の自由関数形の呼出箇所では ECX は設定されない')
                lines.append('    // （直前の呼出の残り）。本体が this を使う形跡は呼出側に')
                lines.append('    // 無いため、thiscall 形で 0 を渡す。')
                lines.append('    type F = extern "thiscall" fn(u32) -> ();')
                lines.append('    unsafe { fo3_retain::call::<F>(0x00c24b70)(0) }')
            elif key == '006a0250':
                lines.append('    fo3_retain::trace_slot(0x006a0250);')
                lines.append('    // 実バイナリ: mov ecx, 0x1090a78; push text; call —')
                lines.append('    // thiscall（this, text）の 1 スタック引数。接口の第 3 引数')
                lines.append('    // （正典の 0 リテラル）はスタックには存在しない。')
                lines.append('    type F = extern "thiscall" fn(u32, u32) -> ();')
                lines.append('    unsafe { fo3_retain::call::<F>(0x006a0250)(this, text) }')
            elif key == '006e3e40':
                lines.append('    fo3_retain::trace_slot(0x006e3e40);')
                lines.append('    // 正典の戻りは i32（@@YAHXZ）。接口は u8 のため下位バイトを取る。')
                lines.append('    type F = extern "C" fn() -> i32;')
                lines.append('    unsafe { fo3_retain::call::<F>(0x006e3e40)() as u8 }')
            lines.append('}')
            lines.append('')
        elif name in NAMED:
            seen[name] = 'named'
            va_note = {
                'allocate86': '0x0086b930 への転送',
            }.get(name, 'inline 再現')
            lines.append(f'/// 名前付きスロット（{va_note}）')
            lines.append(f'pub unsafe fn {name}({params_s}){sig_ret} {{')
            lines.append(NAMED_BODIES[name])
            lines.append('}')
            lines.append('')
        else:
            problems.append(f'{name}: unclassified function')
    if problems:
        print('PROBLEMS:')
        for p in problems:
            print(' ', p)
        sys.exit(1)
    from collections import Counter
    print('slots:', len(seen), Counter(seen.values()), file=sys.stderr)
    sys.stdout.write('\n'.join(lines))


if __name__ == '__main__':
    main()
