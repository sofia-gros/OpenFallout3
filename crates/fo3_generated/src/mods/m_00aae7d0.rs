pub fn g00aae7d0_m_FUN_00aae7d0_0(env: &mut Env, this_: u32, item: u32) -> i32 {
    let mut count: u32 = 0;
    let mut i: u32 = 0;
    let mut p: u32 = 0;
    let mut target: i32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    __pc = if ((i as u32) < (count as u32)) { 6 } else { 1 };
    }
    3 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 2;
    }
    4 => {
    let __t2 = p;
    p = env.ptr_add(__t2, 4);
    __pc = 3;
    }
    5 => {
    return (i as i32);
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<i32>(p) as i32) == (target as i32)) { 5 } else { 4 };
    }
    7 => {
    target = (item as i32);
    __pc = 2;
    }
    8 => {
    p = (env.fix::<u32>(this_ + 160) as u32);
    __pc = 7;
    }
    9 => {
    __pc = if ((count as u32) > (0 as u32)) { 8 } else { 1 };
    }
    10 => {
    i = (0 as u32);
    __pc = 9;
    }
    11 => {
    count = ((env.fix::<u32>(this_ + 168) as u16) as u32);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return 0;
}
