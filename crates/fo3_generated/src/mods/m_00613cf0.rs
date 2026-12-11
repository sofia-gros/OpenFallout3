pub fn g00613cf0_m_Clear_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 48) as u32) & ((!1) as u32));
    env.set_fix::<u32>(this_ + 48, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00613cf0_m_FUN_00613cf0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(this_ + 12) != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 8) != PTR_NULL) { 3 } else { 2 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if (env.fix::<u32>(this_ + 4) != PTR_NULL) { 5 } else { 4 };
    }
    _ => { break; }
    }
    }
}
