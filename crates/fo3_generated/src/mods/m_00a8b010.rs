pub fn g00a8b010_m_Unlink_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(this_ + 28);
    env.set_fix::<u32>(env.fix::<u32>(this_ + 32) + 28, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 32) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t2 = env.fix::<u32>(this_ + 32);
    env.set_fix::<u32>(env.fix::<u32>(this_ + 28) + 32, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 28) != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    let __t3 = env.fix::<u32>(this_ + 28);
    env.set_gptr(3, __t3);
    __pc = 5;
    }
    7 => {
    __pc = if (env.gptr(3) == this_) { 6 } else { 5 };
    }
    8 => {
    let __t4 = env.fix::<u32>(this_ + 32);
    env.set_gptr(2, __t4);
    __pc = 7;
    }
    9 => {
    __pc = if (env.gptr(2) == this_) { 8 } else { 7 };
    }
    10 => {
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
