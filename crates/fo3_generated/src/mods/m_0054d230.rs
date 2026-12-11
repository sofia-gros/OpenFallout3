pub fn g0054d230_m_FUN_0054d230_0(env: &mut Env, this_: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 5;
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
    __pc = if ((i as i32) < (3 as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (env.fix::<u32>((this_ as u32) + ((i as u32) * 4))).swap_bytes();
    env.set_fix::<u32>(((this_ as u32) + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    5 => {
    let __t3 = (env.fix::<u32>(this_ + 16)).swap_bytes();
    env.set_fix::<u32>(this_ + 16, __t3);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
