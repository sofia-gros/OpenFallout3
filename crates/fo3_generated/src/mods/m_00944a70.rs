pub fn g00944a70_m_FUN_00944a70_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut result: bool = false;
    let mut i: u32 = 0;
    let mut name: u32 = 0;
    let mut found: bool = false;
    let mut j: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t4 = i;
    i = ((__t4) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if (((i as u32) < (env.fix::<u32>(other + 16) as u32)) && result) { 12 } else { 1 };
    }
    4 => {
    let __t1 = false;
    result = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if (!found) { 4 } else { 2 };
    }
    6 => {
    let __t3 = j;
    j = ((__t3) + 1);
    __pc = 7;
    }
    7 => {
    __pc = if (((j as u32) < (env.fix::<u32>(this_ + 8) as u32)) && (!found)) { 9 } else { 5 };
    }
    8 => {
    let __t2 = true;
    found = __t2;
    __pc = 6;
    }
    9 => {
    __pc = if ((({ let __a = name; let __b = env.fix::<u32>(env.fix::<u32>(this_ + 12) + ((j as u32) * 4)); let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } }) as i32) == (0 as i32)) { 8 } else { 6 };
    }
    10 => {
    j = (0 as u32);
    __pc = 7;
    }
    11 => {
    found = false;
    __pc = 10;
    }
    12 => {
    name = env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(other + 12) + ((i as u32) * 4)) + 0);
    __pc = 11;
    }
    13 => {
    i = (0 as u32);
    __pc = 3;
    }
    14 => {
    result = true;
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return false;
}
