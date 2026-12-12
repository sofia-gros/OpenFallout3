#!/usr/bin/env python3
"""MSVC マングル名の構造デコーダ（FFI 生成用）。

gen/msvc_sig.py の走査方式（本コーパスで往復検証済み）を土台に、
テキストではなく構造化した型と呼出規約文字を返す。FFI 宣言に必要な
範囲を扱う: プリミティブ、ポインタ/参照、enum (W4)、クラス/構造体
（修飾名）、関数ポインタ (P6/Q6)、メンバ関数ポインタ (P8)、
テンプレート名要素 (?$...)、型/名前の後方参照、可変長引数。

表現可能性の判定はここでは行わない（型 AST を返すだけ）。
デコードできない場合は DecodeFail（理由文字列つき）。
"""
import re


class DecodeFail(Exception):
    pass


# 型後方参照テーブルの規則（実証で確定）:
# - テーブルは引数リスト専用（戻り値の型は含めない。戻り値内部の
#   後方参照は戻り値自身のテーブルで解決する）。
# - 登録されるのは符号化が2文字以上の型のみ（1文字の基本型は登録
#   されない。'_N' 等の2文字基本型は登録される）。
# - 通常の複合型は符号化の開始時点でスロットを取る（外側から先に
#   登録）。例: 'PAX' の後方参照は void ではなく void* を指す。
#   実証: InitTile(Tile*, const char*, Tile*) の第3引数 '0' = Tile*
#   （f3_decomp/src/bsmenu/tile3d.cpp:94）。
# - ただし関数ポインタ型 (P6/Q6) とメンバ関数ポインタ型 (P8) は
#   符号化全体を読み終えた後にスロットを取る（後に登録）。
#   実証: List::FUN_0062e600 の引数 int(__cdecl*)(Item*, Item*) で、
#   関数ポインタ内部の後方参照 '0' は Item* を指す
#   （f3_decomp/src/f3staging/f3blk_00620000_o2.cpp:4386）。
# - 同じ型の2回目の出現は後方参照として符号化されるため、復号側で
#   完全な符号化に出会うのは常に初出であり、重複排除は不要。


PRIM = {
    "X": ("void",), "D": ("i8",), "C": ("i8",), "E": ("u8",),
    "F": ("i16",), "G": ("u16",), "H": ("i32",), "I": ("u32",),
    "J": ("i32",), "K": ("u32",), "M": ("f32",), "N": ("f64",),
    "W": ("wchar",),
}
PRIM2 = {"_N": ("bool",), "_W": ("wchar",), "_J": ("i64",),
         "_K": ("u64",), "_F": ("i16",)}

# 呼出規約文字 -> (名前, Rust ABI 文字列 or None)
CONVENTIONS = {
    "A": ("cdecl", "cdecl"), "B": ("cdecl", "cdecl"),
    "C": ("pascal", None), "D": ("pascal", None),
    "E": ("thiscall", "thiscall"), "F": ("thiscall", "thiscall"),
    "G": ("stdcall", "stdcall"), "H": ("stdcall", "stdcall"),
    "I": ("fastcall", "fastcall"), "J": ("fastcall", "fastcall"),
    "M": ("clrcall", None), "N": ("clrcall", None),
    "O": ("vectorcall", None), "P": ("vectorcall", None),
    "Q": ("regcall", None), "R": ("regcall", None),
}

STATIC_ACCESS = set("CDKLST")
FREE_ACCESS = set("YZ")


class Decoder:
    def __init__(self, sym):
        self.s = sym
        self.names = []   # 名前後方参照テーブル
        self.types = []   # 型後方参照テーブル

    # ---- 後方参照テーブル ----
    def _add_name(self, n):
        if n not in self.names:
            self.names.append(n)

    def _reserve_type(self):
        """複合型のスロットを符号化開始時点で確保する。満杯なら None。"""
        if len(self.types) < 10:
            self.types.append(None)
            return len(self.types) - 1
        return None

    def _fill_type(self, idx, t):
        if idx is not None:
            self.types[idx] = t

    def _note_leaf_type(self, t):
        """完成した型をテーブル末尾に登録する。2文字基本型と、
        符号化を読み終えた関数ポインタ型がこれに当たる。"""
        if len(self.types) < 10:
            self.types.append(t)

    # ---- 修飾名 ----
    def _read_element(self, i):
        """名前要素を1つ読む。(要素文字列, 次位置, 数字後方参照か) を返す。
        テンプレート要素 '?$Name@<args>' は args を型として読み飛ばし、
        要素としては '?$Name' を返す（FFI では不透明でよい）。"""
        s = self.s
        if i >= len(s):
            raise DecodeFail("eof in name")
        c = s[i]
        if c.isdigit():
            idx = int(c)
            if idx >= len(self.names):
                raise DecodeFail("name backref %d" % idx)
            return self.names[idx], i + 1, True
        if s.startswith("?$", i):
            j = i + 2
            while j < len(s) and (s[j].isalnum() or s[j] in "_$"):
                j += 1
            if j == i + 2:
                raise DecodeFail("empty template name")
            elem = s[i:j]
            self._add_name(elem)
            # テンプレート引数: '@' の後に引数が連結し、'@' で終わる。
            # 引数リスト終端の '@' は消費せず、修飾名の尾部処理に委ねる
            # （数字後方参照と同じく、尾部の '@' 規則で処理される）。
            if j < len(s) and s[j] == "@":
                j += 1
                while j < len(s) and s[j] != "@":
                    if s.startswith("$$C", j):
                        # cv 付き型引数 '$$C' + cv 1文字 + 型
                        _t, j = self.decode_type(j + 4)
                    elif s[j] == "$":
                        # 定数引数 '$' + 種別1文字 + 符号化数値
                        # （数字1文字、または英字ニブル列＋'@' 終端）
                        j += 2
                        if j < len(s) and s[j].isdigit():
                            j += 1
                        else:
                            while j < len(s) and s[j] != "@":
                                j += 1
                            j += 1  # 数値終端の '@'
                    else:
                        _t, j = self.decode_type(j)
            return elem, j, False
        j = i
        while j < len(s) and (s[j].isalnum() or s[j] in "_$"):
            j += 1
        if j == i:
            raise DecodeFail("bad name element at %d" % i)
        name = s[i:j]
        self._add_name(name)
        return name, j, False

    def _read_tail(self, i, last_was_digit=False):
        """最初の要素を読んだ後の残りを読む（msvc_sig と同じ規則）。
        (最後の要素, 次位置) を返す。"""
        s = self.s
        last = None
        while True:
            if i >= len(s):
                raise DecodeFail("eof in qualified name")
            c = s[i]
            if c == "@":
                if last_was_digit:
                    return last, i + 1
                if i + 1 < len(s) and s[i + 1] == "@":
                    return last, i + 2
                i += 1
                last, i, last_was_digit = self._read_element(i)
            elif c.isdigit():
                last, i, last_was_digit = self._read_element(i)
            elif last_was_digit and (c.isalpha() or c in "_$?"):
                # 数字後方参照要素の直後は区切りなしで次要素が続く
                last, i, last_was_digit = self._read_element(i)
            else:
                raise DecodeFail("expected @ in qualified name")

    def parse_qualified(self, i):
        """修飾名を読む。(先頭要素, 次位置) を返す。"""
        first, i, was_digit = self._read_element(i)
        _last, i = self._read_tail(i, was_digit)
        return first, i

    # ---- 型 ----
    def _read_msvc_int(self, i):
        """MSVC の符号化整数（配列次元数など）。(値, 次位置) を返す。
        数字1文字は 1..10、英字ニブル列＋'@' はそれ以上を表す。
        FFI では消費文字数だけが本質で、値自体は次元数にのみ使う。"""
        s = self.s
        if i >= len(s):
            raise DecodeFail("eof in int")
        c = s[i]
        if c.isdigit():
            return int(c) + 1, i + 1
        v = 0
        j = i
        while j < len(s) and s[j] != "@":
            ch = s[j]
            if not ("A" <= ch <= "P"):
                raise DecodeFail("bad int char %s" % ch)
            v = v * 16 + (ord(ch) - 65)
            j += 1
        if j >= len(s):
            raise DecodeFail("eof in int")
        return v + 10, j + 1

    def decode_type(self, i):
        s = self.s
        if i >= len(s):
            raise DecodeFail("eof in type")
        c = s[i]
        if c.isdigit():
            idx = int(c)
            if idx >= len(self.types):
                raise DecodeFail("type backref %d" % idx)
            t = self.types[idx]
            if t is None:
                raise DecodeFail("type backref %d (in progress)" % idx)
            return t, i + 1
        if c == "W" and i + 1 < len(s) and s[i + 1] == "4":
            # W4<修飾名> = enum（PRIM の wchar より優先）
            slot = self._reserve_type()
            name, j = self.parse_qualified(i + 2)
            t = ("enum", name)
            self._fill_type(slot, t)
            return t, j
        if c in PRIM:
            # 1文字の基本型はテーブルに登録されない
            return PRIM[c], i + 1
        if c == "_":
            t = PRIM2.get(s[i:i + 2])
            if t is None:
                raise DecodeFail("prim2 %s" % s[i:i + 2])
            # 2文字の基本型はテーブルに登録される
            self._note_leaf_type(t)
            return t, i + 2
        if c == "P" and i + 1 < len(s) and s[i + 1] == "Q":
            # メンバデータポインタ 'PQ' + クラス修飾名 + メンバ型
            slot = self._reserve_type()
            _cls, j = self.parse_qualified(i + 2)
            inner, j = self.decode_type(j)
            t = ("memptr", inner, ())
            self._fill_type(slot, t)
            return t, j
        if c == "Y":
            # 配列型 'Y' + 次元数 + 各次元 + 要素型
            slot = self._reserve_type()
            ndims, j = self._read_msvc_int(i + 1)
            for _ in range(ndims):
                _dim, j = self._read_msvc_int(j)
            elem, j = self.decode_type(j)
            t = ("arr", elem)
            self._fill_type(slot, t)
            return t, j
        if c in "PABQR":
            # ポインタ/参照。2文字目が cv 修飾（ABCD）。
            # 'P' + 'I'-'L' + cv の形は __restrict 等の属性つきポインタ
            # （実証: 'PIAM' = float* __restrict。ABI は通常ポインタと同じ）。
            # 'P6'/'Q6' は関数ポインタ、'P8' はメンバ関数ポインタ。
            # 'A'/'R' は参照、'P'/'Q'/'B' はポインタ系。
            if i + 1 >= len(s):
                raise DecodeFail("eof in ptr")
            cv = s[i + 1]
            if cv == "6":
                # 関数ポインタ: スロットは符号化全体の後に取る
                conv = s[i + 2] if i + 2 < len(s) else "?"
                j = i + 3
                if j < len(s) and s[j] == "?":
                    j += 2  # UDT 戻り値の '?' 接頭辞
                ret, j = self.decode_type(j)
                params, j, _va = _decode_params(self, j)
                t = ("fnptr", conv, ret, tuple(params))
                self._note_leaf_type(t)
                return t, j
            if cv == "8":
                # メンバ関数ポインタ: 関数ポインタと同様に後に登録
                _cls, j = self.parse_qualified(i + 2)
                # access/cv/conv + 戻り値 + 引数を通常関数として読む
                _acc, j = s[j], j + 3
                ret, j = self.decode_type(j)
                params, j, _va = _decode_params(self, j)
                t = ("memptr", ret, tuple(params))
                self._note_leaf_type(t)
                return t, j
            slot = self._reserve_type()
            if cv in "IJKL" and i + 2 < len(s) and s[i + 2] in "ABCD" \
                    and c == "P":
                # 属性つきポインタ: 属性文字の次の文字が本当の cv
                inner, j = self.decode_type(i + 3)
                t = ("ptr", s[i + 2] in "BD", inner)
                self._fill_type(slot, t)
                return t, j
            if cv not in "ABCD":
                raise DecodeFail("ptr cv %s" % cv)
            inner, j = self.decode_type(i + 2)
            kind = "ref" if c in "AR" else "ptr"
            t = (kind, cv in "BD", inner)
            self._fill_type(slot, t)
            return t, j
        if c in "UTV":
            slot = self._reserve_type()
            name, j = self.parse_qualified(i + 1)
            if name is None:
                raise DecodeFail("empty struct name")
            t = ("agg", name)
            self._fill_type(slot, t)
            return t, j
        raise DecodeFail("type code %s" % c)


def _decode_params(d, i):
    """引数リストを読む。([型], 次位置, 可変長か) を返す。"""
    s = d.s
    params = []
    if s[i:i + 2] == "XZ":
        return params, i + 2, False
    while True:
        if i >= len(s):
            raise DecodeFail("eof in params")
        if s[i] == "Z":
            # 名前つき引数の直後の 'Z' は可変長引数
            return params, i + 1, len(params) > 0
        if s[i] == "@":
            if i + 1 < len(s) and s[i + 1] == "Z":
                return params, i + 2, False
            raise DecodeFail("stray @ in params")
        t, i = d.decode_type(i)
        params.append(t)


def decode_function(sym):
    """関数シンボルを構造化デコードする。

    戻り値 dict: kind ('free'|'method'|'ctor'|'dtor'|'operator'),
    is_static, is_const, conv_char, conv_name, rust_abi (or None),
    ret (型 or None), params ([型]), varargs (bool), name, scopes。
    デコード不能は DecodeFail。
    """
    if not sym or not sym.startswith("?"):
        raise DecodeFail("not a mangled name")
    d = Decoder(sym)
    s = sym
    if s.startswith("??"):
        body = s[2:]
        if body.startswith("_"):
            code, off = body[:2], 2
        else:
            code, off = body[:1], 1
        if code in ("0", "1"):
            cls, i, was_digit = d._read_element(2 + off)
            if not cls:
                raise DecodeFail("ctor/dtor without class")
            _last, i = d._read_tail(i, was_digit)
            if i + 2 >= len(s):
                raise DecodeFail("eof at ctor access")
            access, cv, conv = s[i], s[i + 1], s[i + 2]
            i += 3
            if i < len(s) and s[i] == "@":
                i += 1  # ctor/dtor の空の戻り値スロット
            params, i, varargs = _decode_params(d, i)
            cname, rust_abi = CONVENTIONS.get(conv, (None, None))
            if cname is None:
                raise DecodeFail("unknown conv char %s" % conv)
            return {"kind": "ctor" if code == "0" else "dtor",
                    "is_static": False, "is_const": cv in "BD",
                    "is_instance": True,
                    "conv_char": conv, "conv_name": cname,
                    "rust_abi": rust_abi,
                    "ret": None, "params": params, "varargs": varargs,
                    "name": cls, "scopes": [cls]}
        # その他の特殊名（演算子・削除デストラクタ等）は通常関数と
        # 同じ符号化チャンクを持つものとして読む。
        cls, i, was_digit = d._read_element(2 + off)
        _last, i = d._read_tail(i, was_digit)
        return _decode_after_name(d, i, kind="operator", name="?" + code)
    m = re.match(r"\?([^@]*)", s)
    name = m.group(1)
    if not name:
        raise DecodeFail("empty name")
    d._add_name(name)
    i = 1 + len(name)
    _last, i = d._read_tail(i)
    return _decode_after_name(d, i, kind=None, name=name)


def _decode_after_name(d, i, kind, name):
    s = d.s
    if i >= len(s):
        raise DecodeFail("no encoding chunk")
    access = s[i]
    is_free = access in FREE_ACCESS
    is_static = access in STATIC_ACCESS
    i += 1
    if access == "W":
        # 仮想サンク: this 調整量を読み飛ばす（数字1文字、または
        # 英字列＋'@' 終端の符号化数値）。以降は通常の仮想メンバ
        # 関数として読む。
        if i < len(s) and s[i].isdigit():
            i += 1
        elif i < len(s) and s[i].isalpha():
            while i < len(s) and s[i].isalpha():
                i += 1
            if i < len(s) and s[i] == "@":
                i += 1
    is_const = False
    if is_free or is_static:
        if i >= len(s):
            raise DecodeFail("eof at conv")
        conv = s[i]
        i += 1
    else:
        if i + 1 >= len(s):
            raise DecodeFail("eof at cv/conv")
        is_const = s[i] in "BD"
        conv = s[i + 1]
        i += 2
    cname, rust_abi = CONVENTIONS.get(conv, (None, None))
    if cname is None:
        raise DecodeFail("unknown conv char %s" % conv)
    if i < len(s) and s[i] == "?":
        i += 2  # UDT 戻り値に付く '?' + cv 接頭辞
    ret, i = d.decode_type(i)
    # 型後方参照テーブルは引数リスト専用（戻り値の型は含めない）
    d.types = []
    params, i, varargs = _decode_params(d, i)
    if kind is None:
        kind = "free" if is_free else "method"
    return {"kind": kind, "is_static": is_static, "is_const": is_const,
            "is_instance": not is_free and not is_static,
            "conv_char": conv, "conv_name": cname, "rust_abi": rust_abi,
            "ret": ret, "params": params, "varargs": varargs,
            "name": name, "scopes": []}


# ---- 型 -> Rust FFI 型（表現可能性つき） ----

class NotRepresentable(Exception):
    def __init__(self, category):
        self.category = category


RUST_PRIM = {
    "void": "()", "bool": "bool", "i8": "i8", "u8": "u8",
    "i16": "i16", "u16": "u16", "i32": "i32", "u32": "u32",
    "i64": "i64", "u64": "u64", "f32": "f32", "f64": "f64",
    "wchar": "u16",
}

STACK_SIZE = {
    "bool": 4, "i8": 4, "u8": 4, "i16": 4, "u16": 4, "wchar": 4,
    "i32": 4, "u32": 4, "f32": 4, "i64": 8, "u64": 8, "f64": 8,
}


def rust_type(t, position):
    """型 AST -> Rust 型文字列。position は 'param'|'ret'|'pointee'。
    値渡し集約型など表現できない場合は NotRepresentable を送出。"""
    tag = t[0]
    if tag in RUST_PRIM:
        return RUST_PRIM[tag]
    if tag in ("ptr", "ref"):
        is_const = t[1]
        return "*const u8" if is_const else "*mut u8"
    if tag == "enum":
        return "i32"
    if tag == "fnptr":
        return "*mut u8"
    if tag == "arr":
        if position == "ret":
            raise NotRepresentable("aggregate_return")
        return "*mut u8"
    if tag == "agg":
        if position == "pointee":
            return "*mut u8"
        raise NotRepresentable(
            "aggregate_return" if position == "ret" else "aggregate_param")
    if tag == "memptr":
        if position == "pointee":
            return "*mut u8"
        raise NotRepresentable("member_pointer")
    raise NotRepresentable("unknown_type_%s" % tag)


def stack_size(t):
    """スタック引数としてのバイト数。不明なら None。"""
    tag = t[0]
    if tag in STACK_SIZE:
        return STACK_SIZE[tag]
    if tag in ("ptr", "ref", "enum", "fnptr", "arr"):
        return 4
    return None
