pub fn g0054d260_m_FUN_0054d260_0(env: &mut Env, this_: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (4 as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (env.fix::<u32>((this_ + 0) + ((i as u32) * 4))).swap_bytes();
    env.set_fix::<u32>(((this_ + 0) + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    let __t3 = 0;
    i = __t3;
    __pc = 2;
    }
    5 => {
    let __t4 = (env.fix::<u32>(this_ + 20)).swap_bytes();
    env.set_fix::<u32>(this_ + 20, __t4);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
