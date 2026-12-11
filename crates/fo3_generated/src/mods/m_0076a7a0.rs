pub fn g0076a7a0_fn_0(env: &mut Env, a: f32, b: f32, mode: i32) -> f32 {
    let mut x: f32 = 0.0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return x;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = 0.0f32;
    x = __t1;
    __pc = 2;
    }
    4 => {
    __pc = if ((x as f64) < (0.0f32 as f64)) { 3 } else { 2 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    let __t2 = 0.0f32;
    x = __t2;
    __pc = 5;
    }
    7 => {
    __pc = if ((x as f64) > (0.0f32 as f64)) { 6 } else { 5 };
    }
    8 => {
    let __sw: i64 = ((mode as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 7 } else if __sw == ((1 as i64) as i64) { 4 } else { 1 };
    }
    9 => {
    x = (env.x87_add((a as f64), (b as f64)) as f32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
