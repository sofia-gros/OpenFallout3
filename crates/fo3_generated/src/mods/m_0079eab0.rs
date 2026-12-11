pub fn g0079eab0_m_FUN_0079eab0_0(env: &mut Env, this_: u32, value: u32) -> () {
    let mut size: u32 = 0;
    let mut i: u32 = 0;
    let mut cursor: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((i as u32) < (size as u32)) { 6 } else { 0 };
    }
    2 => {
    cursor = env.ptr_add(cursor, 104);
    __pc = 1;
    }
    3 => {
    i = ((i) + 1);
    __pc = 2;
    }
    4 => {
    return;
    __pc = 3;
    }
    5 => {
    let __t1 = false;
    env.set_fix::<bool>(cursor + 10, __t1);
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<u32>(cursor + 0) == value) || (env.fix::<u32>(cursor + 4) == value)) { 5 } else { 3 };
    }
    7 => {
    cursor = (env.fix::<u32>(this_ + 156) as u32);
    __pc = 6;
    }
    8 => {
    __pc = if ((i as u32) < (size as u32)) { 7 } else { 0 };
    }
    9 => {
    size = env.fix::<u32>(this_ + 36);
    i = (0 as u32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
