//! b034_mopp_aabb_vm のテスト（トレース由来の独立リテラルで検証する）。

#![cfg(test)]

use crate::b034_mopp_aabb_vm::*;



#[derive(Default)]
struct Recorder {
    hits: Vec<u32>,
    checks: Vec<(TempAabb, usize)>,
    errors: u32,
}

impl MoppQueryObject for Recorder {
    fn check_collision(&mut self, aabb: TempAabb, _q: &AabbQueryInt, pc: &[u8]) -> bool {
        self.checks.push((aabb, pc.first().copied().unwrap_or(0) as usize));
        true
    }
    fn check_collision2(&mut self, aabb: TempAabb, q: &AabbQueryInt, pc: &[u8]) -> bool {
        self.check_collision(aabb, q, pc)
    }
    fn add_hit(&mut self, primitive: u32, _p: [u32; 4]) {
        self.hits.push(primitive);
    }
    fn unknown_command(&mut self, _v: AabbVmVariant, _l: u32) {
        self.errors += 1;
    }
}

fn query() -> AabbQueryInt {
    AabbQueryInt {
        offset: [0, 0, 0],
        shift: 0,
        primitive_offset: 100,
        properties: [0; 4],
    }
}

#[test]
fn terminal_small_and_offset() {
    let mut rec = Recorder::default();
    // 0x35 = 終端 5、プリミティブオフセット 100 が加わる。
    run_aabb_vm(AabbVmVariant::Float, &query(), &[0x35], 0, TempAabb::default(), 1.0, &mut rec);
    assert_eq!(rec.hits, vec![105]);
    // 0x09 で +7 してから 0x50 終端 3。
    let mut rec2 = Recorder::default();
    run_aabb_vm(
        AabbVmVariant::Float,
        &query(),
        &[0x09, 7, 0x50, 3],
        0,
        TempAabb::default(),
        1.0,
        &mut rec2,
    );
    assert_eq!(rec2.hits, vec![110]);
}

#[test]
fn cut_then_terminal() {
    let mut rec = Recorder::default();
    // 0x26 カット（軸0: 2..5）、続いて終端 0x30。
    let code = [0x26, 2, 5, 0x30];
    run_aabb_vm(AabbVmVariant::Float, &query(), &code, 0, TempAabb::default(), 2.0, &mut rec);
    assert_eq!(rec.hits, vec![100]);
    assert_eq!(rec.checks[0].0.min[0], 4.0);
    assert_eq!(rec.checks[0].0.max[0], 10.0);
}

#[test]
fn jump_over_terminal() {
    let mut rec = Recorder::default();
    // 0x05 ジャンプ +1 で終端 0x31 を飛ばし 0x32 へ。
    let code = [0x05, 1, 0x31, 0x32];
    run_aabb_vm(AabbVmVariant::Sphere, &query(), &code, 0, TempAabb::default(), 1.0, &mut rec);
    assert_eq!(rec.hits, vec![102]);
}
