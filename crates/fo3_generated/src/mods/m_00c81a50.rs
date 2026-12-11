pub fn g00c81a50_m_FUN_00c81a50_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut q: u32 = 0;
    let mut kind: i32 = 0;
    let mut __pc: u32 = 22;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 2;
    }
    2 => {
    __pc = 0;
    }
    3 => {
    return;
    __pc = 1;
    }
    4 => {
    __pc = if ((kind as i32) != (7 as i32)) { 3 } else { 1 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    __pc = if ((kind as i32) == (6 as i32)) { 5 } else { 4 };
    }
    7 => {
    __pc = 1;
    }
    8 => {
    __pc = if (!(q != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    kind = (if (q != PTR_NULL) { (env.fix::<u8>(q + 216) as i32) } else { 0 });
    __pc = 8;
    }
    10 => {
    q = (env.fix::<u32>(p + 8) as u32);
    __pc = 9;
    }
    11 => {
    return;
    __pc = 1;
    }
    12 => {
    __pc = if ((env.fix::<i32>(this_ + 32) as i32) == (1 as i32)) { 10 } else { 11 };
    }
    13 => {
    __pc = 1;
    }
    14 => {
    __pc = if ((kind as i32) != (env.fix::<i32>(this_ + 32) as i32)) { 13 } else { 12 };
    }
    15 => {
    __pc = 1;
    }
    16 => {
    __pc = if (!(q != PTR_NULL)) { 15 } else { 14 };
    }
    17 => {
    kind = (if (q != PTR_NULL) { (env.fix::<u8>(q + 216) as i32) } else { 0 });
    __pc = 16;
    }
    18 => {
    q = (env.fix::<u32>(p + 8) as u32);
    __pc = 17;
    }
    19 => {
    __pc = if ((env.fix::<i32>(this_ + 32) as i32) == (6 as i32)) { 18 } else { 12 };
    }
    20 => {
    return;
    __pc = 19;
    }
    21 => {
    __pc = if (!(p != PTR_NULL)) { 20 } else { 19 };
    }
    22 => {
    p = env.fix::<u32>(this_ + 16);
    __pc = 21;
    }
    _ => { break; }
    }
    }
}

pub fn g00c81a50_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
