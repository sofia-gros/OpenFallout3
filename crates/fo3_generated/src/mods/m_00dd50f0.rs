pub fn g00dd50f0_m_FUN_00dd50f0_0(env: &mut Env, this_: u32, mode: i32) -> u32 {
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = 30;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = env.g::<f32>(19);
    env.set_fix::<f32>(this_ + 0, __t2);
    __pc = 3;
    }
    5 => {
    __pc = 1;
    }
    6 => {
    let __t3 = env.g::<f32>(20);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 5;
    }
    7 => {
    let __sw: i64 = ((mode as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 6 } else if __sw == ((1 as i64) as i64) { 4 } else { 1 };
    }
    8 => {
    let __t4 = (1 as u8);
    env.set_fix::<u8>(this_ + 20, __t4);
    __pc = 7;
    }
    9 => {
    let __t5 = 10;
    env.set_fix::<i32>(this_ + 8, __t5);
    __pc = 8;
    }
    10 => {
    let __t6 = 1000;
    env.set_fix::<i32>(this_ + 4, __t6);
    __pc = 9;
    }
    11 => {
    let __t7 = 5;
    env.set_fix::<i32>(this_ + 12, __t7);
    __pc = 10;
    }
    12 => {
    let __t8 = 5;
    env.set_fix::<i32>(this_ + 16, __t8);
    __pc = 11;
    }
    13 => {
    let __t9 = env.g::<f32>(18);
    env.set_fix::<f32>(this_ + 0, __t9);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
