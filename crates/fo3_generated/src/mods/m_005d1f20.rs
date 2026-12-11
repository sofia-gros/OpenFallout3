pub fn g005d1f20_fn_0(env: &mut Env, scale: f32, a: bool, b: bool) -> u32 {
    let mut result: u32 = 0;
    let mut p: f32 = 0.0;
    let mut f: f32 = 0.0;
    let mut d: f32 = 0.0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = (15 as u32);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((result as u32) > (15 as u32)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = (env.x87_to_i64((f as f64)) as u32);
    result = __t2;
    __pc = 3;
    }
    5 => {
    let __t3 = (env.x87_to_i64(((p as f64)).ceil()) as u32);
    result = __t3;
    __pc = 3;
    }
    6 => {
    __pc = if ((d as f64) < (0.25f32 as f64)) { 4 } else { 5 };
    }
    7 => {
    d = (env.x87_sub((p as f64), (f as f64)) as f32);
    __pc = 6;
    }
    8 => {
    f = (((p as f64)).floor() as f32);
    __pc = 7;
    }
    9 => {
    let __t4 = (env.x87_to_i64(((p as f64)).floor()) as u32);
    result = __t4;
    __pc = 3;
    }
    10 => {
    let __t5 = (env.x87_to_i64(((p as f64)).ceil()) as u32);
    result = __t5;
    __pc = 3;
    }
    11 => {
    __pc = if a { 9 } else { 10 };
    }
    12 => {
    __pc = if b { 8 } else { 11 };
    }
    13 => {
    p = (env.x87_mul((env.g::<f32>(123) as f64), (scale as f64)) as f32);
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return 0;
}
