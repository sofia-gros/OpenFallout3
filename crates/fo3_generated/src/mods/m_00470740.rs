pub fn g00470740_m_FUN_00470740_0(env: &mut Env, this_: u32, key: u32) -> u32 {
    let mut i: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (20 as i32)) { 5 } else { 1 };
    }
    4 => {
    return ((this_ + 44) + ((i as u32) * 16));
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u32>(((this_ + 44) + ((i as u32) * 16)) + 0) == key) { 4 } else { 2 };
    }
    6 => {
    i = 0;
    __pc = 3;
    }
    7 => {
    return (0 as u32);
    __pc = 6;
    }
    8 => {
    __pc = if (!(key != PTR_NULL)) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
