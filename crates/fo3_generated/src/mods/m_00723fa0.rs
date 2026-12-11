pub fn g00723fa0_m_FUN_00723fa0_0(env: &mut Env, this_: u32) -> u32 {
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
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
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (73 as i32)) { 5 } else { 1 };
    }
    4 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(((this_ + 0) + ((i as u32) * 8)) + 4, __t1);
    __pc = 2;
    }
    5 => {
    let __t2 = (1 as u8);
    env.set_fix::<u8>(((this_ + 0) + ((i as u32) * 8)) + 0, __t2);
    __pc = 4;
    }
    6 => {
    i = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
