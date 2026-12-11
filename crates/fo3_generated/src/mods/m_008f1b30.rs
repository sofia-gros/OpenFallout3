pub fn g008f1b30_fn_0(env: &mut Env, input: u32) -> u32 {
    let mut holder: u32 = 0;
    let mut result: u32 = 0;
    let mut base: u32 = 0;
    let mut in_: u32 = 0;
    let mut sub: u32 = 0;
    let mut d: u32 = 0;
    let mut __pc: u32 = 16;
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
    let __t1 = env.fix::<u32>((base + 8) + 0);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((base != PTR_NULL) && ((env.fix::<i32>(in_ + 4) as i32) == (10 as i32))) { 2 } else { 1 };
    }
    4 => {
    return (0 as u32);
    __pc = 3;
    }
    5 => {
    return env.fix::<u32>((d + 8) + 0);
    __pc = 4;
    }
    6 => {
    __pc = if (d != PTR_NULL) { 5 } else { 4 };
    }
    7 => {
    d = (sub as u32);
    __pc = 6;
    }
    8 => {
    sub = g008f1b30_vdisp_1(env, base);
    __pc = 7;
    }
    9 => {
    __pc = if (((env.fix::<i32>(in_ + 4) as i32) == (9 as i32)) || ((env.fix::<i32>(in_ + 4) as i32) == (11 as i32))) { 8 } else { 3 };
    }
    10 => {
    in_ = (base + 8);
    __pc = 9;
    }
    11 => {
    base = env.fix::<u32>(holder + 0);
    __pc = 10;
    }
    12 => {
    __pc = if (holder != PTR_NULL) { 11 } else { 1 };
    }
    13 => {
    result = (0 as u32);
    __pc = 12;
    }
    14 => {
    let __t2 = input;
    holder = __t2;
    __pc = 13;
    }
    15 => {
    __pc = if (!(holder != PTR_NULL)) { 14 } else { 13 };
    }
    16 => {
    holder = env.fix::<u32>(input + 12);
    __pc = 15;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g008f1b30_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
