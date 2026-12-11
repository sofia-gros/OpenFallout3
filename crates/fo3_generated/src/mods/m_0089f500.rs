pub fn g0089f500_fn_1(env: &mut Env, a: u32, b: u32) -> () {
    let mut hi: u8 = 0;
    let mut lo: u8 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = lo;
    env.set_fix::<u8>(b, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = hi;
    env.set_fix::<u8>(a, __t2);
    __pc = 1;
    }
    3 => {
    lo = env.fix::<u8>(a);
    __pc = 2;
    }
    4 => {
    hi = env.fix::<u8>(b);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g0089f500_fn_0(env: &mut Env, mut pBuffer: u32, mut count: u32) -> () {
    let mut pBlock: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    count = ((count) - 1);
    __pc = if ((((count) - 1) as u32) != (0 as u32)) { 7 } else { 0 };
    }
    2 => {
    let __t1 = (env.ptr_add((pBuffer as u32), (8 as i64)) as u32);
    pBuffer = __t1;
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    pBlock = (pBuffer as u32);
    __pc = 6;
    }
    8 => {
    return;
    __pc = 7;
    }
    9 => {
    __pc = if ((count as u32) <= (0 as u32)) { 8 } else { 7 };
    }
    _ => { break; }
    }
    }
}
