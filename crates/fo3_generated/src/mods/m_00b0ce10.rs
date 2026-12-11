pub fn g00b0ce10_m_FUN_00b9b400_1(env: &mut Env, this_: u32, value: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (value as i32);
    env.set_fix::<i32>(this_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00b0ce10_m_EnsureInitialized_0(env: &mut Env, this_: u32, unused: i32) -> bool {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = true;
    env.set_fix::<bool>(this_ + 696, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if (!env.fix::<bool>(this_ + 696)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
