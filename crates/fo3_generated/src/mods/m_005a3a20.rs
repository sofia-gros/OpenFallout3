pub fn g005a3a20_fn_0(env: &mut Env, current: f32, maximum: f32) -> bool {
    let mut percent: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((percent as i32) > (env.g::<i32>(63) as i32));
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_to_i64(((env.x87_div((current as f64), (maximum as f64)) as f64) * (100.0f64 as f64))) as i32);
    percent = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = 100;
    percent = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((maximum as f64) > (0.0f32 as f64)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return false;
}
