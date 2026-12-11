pub fn g00613cc0_m_FUN_00613cc0_0(env: &mut Env, this_: u32) -> () {
    let mut target: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(target + 48) as u32) | (1 as u32));
    env.set_fix::<u32>(target + 48, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (target != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    target = env.fix::<u32>(this_ + 12);
    __pc = 2;
    }
    4 => {
    let __t2 = ((env.fix::<u32>(target + 48) as u32) | (1 as u32));
    env.set_fix::<u32>(target + 48, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (target != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    target = env.fix::<u32>(this_ + 8);
    __pc = 5;
    }
    7 => {
    let __t3 = ((env.fix::<u32>(target + 48) as u32) | (1 as u32));
    env.set_fix::<u32>(target + 48, __t3);
    __pc = 6;
    }
    8 => {
    __pc = if (target != PTR_NULL) { 7 } else { 6 };
    }
    9 => {
    target = env.fix::<u32>(this_ + 4);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
