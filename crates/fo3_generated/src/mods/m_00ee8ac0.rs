pub fn g00ee8ac0_m_FUN_00ee8ac0_0(env: &mut Env, this_: u32) -> u32 {
    let mut count: u32 = 0;
    let mut i: i32 = 0;
    let mut items: u32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 11;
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
    __pc = if ((i as u32) < (count as u32)) { 6 } else { 1 };
    }
    3 => {
    p = env.ptr_add(p, 4);
    __pc = 2;
    }
    4 => {
    i = ((i) + 1);
    __pc = 3;
    }
    5 => {
    return env.fix::<u32>(items + ((i as u32) * 4));
    __pc = 4;
    }
    6 => {
    __pc = if (env.fix::<u32>(p) != 0) { 5 } else { 4 };
    }
    7 => {
    p = items;
    __pc = 6;
    }
    8 => {
    items = env.fix::<u32>(this_ + 8);
    __pc = 7;
    }
    9 => {
    __pc = if ((i as u32) < (count as u32)) { 8 } else { 1 };
    }
    10 => {
    i = 0;
    __pc = 9;
    }
    11 => {
    count = env.fix::<u32>(this_ + 4);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
