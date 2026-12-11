pub fn g00a46270_m_SetValue_0(env: &mut Env, this_: u32, afValue: f32) -> () {
    let mut r: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (r as u8);
    env.set_fix::<u8>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = afValue;
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    r = __t3;
    __pc = 2;
    }
    4 => {
    let __t4 = 1;
    r = __t4;
    __pc = 2;
    }
    5 => {
    __pc = if (((env.fix::<u8>(this_ + 28) as i32) == (0 as i32)) && ((env.fix::<f32>(this_ + 8) as f64) == (afValue as f64))) { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
