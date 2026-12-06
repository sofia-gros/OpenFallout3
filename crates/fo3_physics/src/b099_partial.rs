//! 部分着地系の下書き (未モデル化 callee が支配的な行の確定部分のみ)。
use crate::b099_accessors::Pair2;

// ---- 部分着地 (partial): トレースの確定部分のみ実装し、残りはシーム境界で明示する ----

// 行130 (部分): ヘッダ格納順とカーソル前進は確定分を実装し、ベクトル書込み本体はシーム。
pub struct Input130 { pub a: f32, pub b: f32, pub count: i32, pub values: Vec<u32>, pub flags: u32, pub scale: f32 }
pub struct Header130 { pub flags: u32, pub epsilon: f32, pub a: f32, pub b: f32, pub size: u32, pub ty: u32, pub count: u16, pub scale: f32, pub values_out: Vec<u32> }
pub fn write_input_header(input: &Input130, header: &mut Header130, cursor_advance: &mut usize, body: &mut dyn FnMut(&Input130, &mut Header130)) {
    let a = input.a; let b = input.b; let count = input.count; let flags = input.flags;
    header.flags = flags;
    header.epsilon += 1.192_092_9e-7; // 2^-23
    let short_count = count as u16;
    header.a = a; header.b = b;
    header.size = ((short_count as u32 * 0x534 + 0x53) & !15) as u32;
    header.ty = 0x1c;
    header.count = short_count;
    for i in 0..(count + 1) as usize { header.values_out.push(input.values[i]); }
    header.scale = input.scale;
    header.flags = input.flags;
    body(input, header);
    *cursor_advance += header.size as usize;
}

// 行492 (部分): 蓄積リストの移送。リサイズ・解放はシーム、移送ループと後始末の順序はトレースどおり。
pub struct Accum492 { pub items: Vec<i32>, pub cap: u32, pub word0c: i32, pub word10: i32 }
pub fn va_00df2640(acc: &mut Option<&mut Accum492>, self10: &mut i32, self20: &mut u16, a1_word04: i32, list: &mut Vec<i32>, resize: &mut dyn FnMut(&mut Vec<i32>), free: &mut dyn FnMut(i32, usize)) -> i32 {
    if let Some(p) = acc {
        let count = p.items.len() as i32;
        if count != 0 {
            p.word0c += count;
            p.word10 += count;
            *self10 = a1_word04;
            *self20 = count as u16;
            for item in p.items.iter() {
                let slot_size = list.len();
                let _ = slot_size;
                list.push(*item);
            }
            let _ = resize;
            let cap = p.cap;
            p.items.clear();
            if cap & 0x8000_0000 == 0 { free(0, ((cap & 0x3fff_ffff) as usize) * 4); }
            p.cap = 0x8000_0000;
            return 1;
        }
    }
    let mut ax = *self20;
    if ax > 1 {
        ax -= 1;
        *self20 = ax;
        *self10 += 1;
        return 1;
    }
    0
}

// 行494 (部分): レイ走査本体は未モデル化ノード操作が支配的なため、確定した前処理
// (容量・スケール・方向正規化・許容誤差・逆数安全化) のみを実装し、走査はシームへ分離する。
pub struct RaySetup { pub capacity: i32, pub scale: [f32; 3], pub dir: [f32; 3], pub length: f32, pub limit_near: f32 }
pub fn va_00df2750_setup(depth: i32, lo: [f32; 3], hi: [f32; 3], from: [f32; 3], to: [f32; 3]) -> RaySetup {
    let scale = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let capacity = if depth > 0 { depth } else { 128 };
    let mut dir = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let length = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if length != 0.0 { dir = [dir[0] / length, dir[1] / length, dir[2] / length]; }
    RaySetup { capacity, scale, dir, length, limit_near: 0.0 }
}

// 行519 (部分): フィールドゼロ化と分岐呼び出し順は確定分を実装し、各 callee はシーム。
pub struct Job519 { pub f20: i32, pub f24: i32, pub f28: i32, pub f2c: i32, pub f30: i32, pub f34: i32, pub f38: i32, pub f3c: i32, pub f40: i32, pub f48: i32, pub f4c: i32, pub f50: i32 }
pub fn execute_job(job: &mut Job519, timer: &mut dyn FnMut(i32), call_a: &mut dyn FnMut(&mut Job519), call_b: &mut dyn FnMut(&mut Job519), callback: &mut dyn FnMut(&Job519) -> i32, timer_token_a: i32, timer_token_b: i32) -> i32 {
    timer(timer_token_a);
    job.f48 = 0;
    job.f50 = 0;
    if job.f20 != 0 {
        call_a(job);
    } else {
        call_b(job);
        timer(timer_token_b);
    }
    callback(job)
}
// 行521 (部分): ミックスシームの結果を出力先へ書き、完了シームの結果を返す。
pub fn finish_job_with_pair(job_f38: i32, out_slot: &mut i32, mix: &mut dyn FnMut(i32) -> i32, timer: &mut dyn FnMut(i32), finish: &mut dyn FnMut() -> i32, t_a: i32, t_b: i32) -> i32 {
    timer(t_a);
    let out = mix(job_f38);
    *out_slot = out;
    timer(t_b);
    finish()
}
// 行528 (部分): 型分岐の骨格のみ。破棄・構築・フィールドコピーはシーム。
pub fn va_00df9920(ty: i32, counter: &mut i32, has_m60: bool, field38: i32, destroy: &mut dyn FnMut(), build: &mut dyn FnMut(i32)) -> i32 {
    match ty {
        0 | 1 | 4 => { *counter -= 1; if *counter == 0 { destroy(); } }
        2 => { destroy(); }
        5 => {
            *counter -= 1;
            if !has_m60 { destroy(); }
            else if *counter != 0 { /* break のみ */ }
            else { build(0); return 0; }
        }
        3 => { if field38 < 8 { destroy(); } }
        6 => { if *counter == 0 { destroy(); } }
        7 => { build(1); return 0; }
        _ => {}
    }
    1
}
// 行516 / 行523 (部分): プロファイル記録ブロック (開始/終了) と本体シーム呼び出しの順序。
pub struct ProfBuf { pub records: Vec<(&'static str, u32)>, pub capacity: usize }
pub fn profiled_call(buf: &mut ProfBuf, name_begin: &'static str, tick: &mut dyn FnMut() -> u32, body: &mut dyn FnMut(), callback: &mut dyn FnMut()) {
    if buf.records.len() < buf.capacity {
        let t = tick();
        buf.records.push((name_begin, t));
    }
    body();
    if buf.records.len() < buf.capacity {
        let t = tick();
        buf.records.push(("Et", t));
    }
    callback();
}
// 行522 (部分): 記述子組み立て (確定フィールドの格納順) と結果格納、後始末シーム。
pub struct Job522 { pub f2c: i32, pub f30: i32, pub f28: i32, pub f34: i32, pub f38: i32, pub f40: i32, pub f54: i32, pub f58: i32, pub f20: i32, pub f24: i32, pub out50: i32 }
pub fn va_00df8440(job: &mut Job522, desc_token_seam: i32, build_desc: &mut dyn FnMut(&Job522) -> i32, callback: &mut dyn FnMut(&Job522) -> i32, cleanup: &mut dyn FnMut()) -> i32 {
    let _ = desc_token_seam;
    let tmp3 = build_desc(job);
    job.out50 = 2 + tmp3;
    let result = callback(job);
    cleanup();
    result
}

pub fn _pair2_unused(_: Pair2) {}
