pub fn g0079be90_m_FUN_0079be90_0(env: &mut Env, this_: u32, scale: f32) -> u8 {
    let mut x: f32 = 0.0;
    let mut whole: f32 = 0.0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.x87_to_i64((if (!((env.x87_sub((whole as f64), (x as f64)) as f64) >= (0.0f64 as f64))) { ((whole as f64) + (1.0f64 as f64)) } else { (whole as f64) })) as i32) as u8);
    __pc = 0;
    }
    2 => {
    whole = ((env.x87_to_i64((x as f64)) as i32) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = (env.x87_div((x as f64), env.r24((env.fix::<u8>(this_ + 0)) as f64)) as f32);
    x = __t1;
    __pc = 2;
    }
    4 => {
    return (1 as u8);
    __pc = 3;
    }
    5 => {
    __pc = if ((x as f64) < env.r24((env.fix::<u8>(this_ + 0)) as f64)) { 4 } else { 3 };
    }
    6 => {
    x = (((scale as f64) * (env.g::<f64>(106) as f64)) as f32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
