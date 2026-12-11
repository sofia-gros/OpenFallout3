pub fn g00ba11a0_fn_0(env: &mut Env, a: f32, mut b: f32, t: f32) -> f32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return b;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_add((a as f64), env.x87_mul(env.x87_sub((b as f64), (a as f64)), (t as f64))) as f32);
    b = __t1;
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
