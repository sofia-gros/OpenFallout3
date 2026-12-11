pub fn g008622e0_m_FreePixelData_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 96, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 100, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 104, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 108, __t4);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if (env.fix::<u32>(this_ + 96) != PTR_NULL) { 5 } else { 0 };
    }
    _ => { break; }
    }
    }
}
