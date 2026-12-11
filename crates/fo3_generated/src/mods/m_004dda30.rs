pub fn g004dda30_m_FUN_004dda30_0(env: &mut Env, this_: u32) -> () {
    let mut owner: u32 = 0;
    let mut object: u32 = 0;
    let mut container: u32 = 0;
    let mut manager: u32 = 0;
    let mut index: u32 = 0;
    let mut entry: u32 = 0;
    let mut text: u32 = 0;
    let mut __pc: u32 = 22;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    index = ((index) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((index as u32) < (env.fix::<u16>(manager + 166) as u32)) { 10 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if ((({ let __a = text; let __b = env.lit_str(&[67, 101, 108, 108, 76, 111, 99, 97, 116, 105, 111, 110, 77, 97, 114, 107, 101, 114]); let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } }) as i32) == (0 as i32)) { 3 } else { 1 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    __pc = if (!(text != PTR_NULL)) { 5 } else { 4 };
    }
    7 => {
    text = env.fix::<u32>(entry + 8);
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if (!(entry != PTR_NULL)) { 8 } else { 7 };
    }
    10 => {
    entry = env.fix::<u32>(env.fix::<u32>(manager + 160) + ((index as u32) * 4));
    __pc = 9;
    }
    11 => {
    let __t1 = (0 as u32);
    index = __t1;
    __pc = 2;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    return;
    __pc = 12;
    }
    14 => {
    __pc = if (!(manager != PTR_NULL)) { 13 } else { 12 };
    }
    15 => {
    manager = env.fix::<u32>(container + 4);
    __pc = 14;
    }
    16 => {
    container = env.fix::<u32>(object + 160);
    __pc = 15;
    }
    17 => {
    return;
    __pc = 16;
    }
    18 => {
    __pc = if (!(object != PTR_NULL)) { 17 } else { 16 };
    }
    19 => {
    object = env.fix::<u32>(owner + 0);
    __pc = 18;
    }
    20 => {
    return;
    __pc = 19;
    }
    21 => {
    __pc = if (!(owner != PTR_NULL)) { 20 } else { 19 };
    }
    22 => {
    owner = env.fix::<u32>(this_ + 196);
    __pc = 21;
    }
    _ => { break; }
    }
    }
}

pub fn g004dda30_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
