pub fn g0047ca30_fn_0(env: &mut Env, mut value: f32, step: f32) -> f32 {
    let mut add: i32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_mul(env.r24(((((env.x87_to_i64((value as f64)) as i32) as i32) + (add as i32))) as f64), (step as f64)) as f32);
    __pc = 0;
    }
    2 => {
    add = (if ((env.x87_sub((value as f64), env.r24(((env.x87_to_i64((value as f64)) as i32)) as f64)) as f64) < (0.5f64 as f64)) { 0 } else { 1 });
    __pc = 1;
    }
    3 => {
    let __t1 = (env.x87_div((value as f64), (step as f64)) as f32);
    value = __t1;
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
