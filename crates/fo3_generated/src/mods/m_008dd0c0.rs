pub fn g008dd0c0_m_FUN_008dd0c0_0(env: &mut Env, this_: u32, out: u32) -> u32 {
    let mut flag: bool = false;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return out;
    __pc = 0;
    }
    2 => {
    let __t1 = flag;
    env.set_fix::<bool>(out, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = true;
    flag = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = false;
    flag = __t3;
    __pc = 2;
    }
    5 => {
    __pc = if (((env.fix::<u8>(this_ + 216) as i32) == (7 as i32)) || ((env.fix::<u8>(this_ + 216) as i32) == (6 as i32))) { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
