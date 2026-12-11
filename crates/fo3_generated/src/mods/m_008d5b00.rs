pub fn g008d5b00_fn_2(env: &mut Env, o: u32) -> u32 {
    let mut __pc: u32 = 3;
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
    return (env.fix::<i32>(o + 8) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((o != PTR_NULL) && (env.fix::<i32>(o + 8) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008d5b00_fn_0(env: &mut Env, a: u32, m: u32) -> () {
    let mut o: u32 = 0;
    let mut kind: u32 = 0;
    let mut expected: u32 = 0;
    let mut d: u32 = 0;
    let mut flags: u32 = 0;
    let mut cur: u32 = 0;
    let mut merged: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = merged;
    env.set_fix::<u32>(d + 28, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (d != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t2 = g008d5b00_fn_2(env, o);
    d = __t2;
    __pc = 3;
    }
    5 => {
    merged = ((((((flags as u32) ^ (kind as u32)) as u32) & (7 as u32)) as u32) ^ (flags as u32));
    __pc = 4;
    }
    6 => {
    return;
    __pc = 5;
    }
    7 => {
    __pc = if ((expected != 0) && ((expected as u32) != (cur as u32))) { 6 } else { 5 };
    }
    8 => {
    return;
    __pc = 7;
    }
    9 => {
    __pc = if ((kind as u32) == (cur as u32)) { 8 } else { 7 };
    }
    10 => {
    cur = ((flags as u32) & (7 as u32));
    __pc = 9;
    }
    11 => {
    flags = (if (d != PTR_NULL) { env.fix::<u32>(d + 28) } else { (0 as u32) });
    __pc = 10;
    }
    12 => {
    d = g008d5b00_fn_2(env, o);
    __pc = 11;
    }
    13 => {
    expected = env.fix::<u32>(m + 12);
    __pc = 12;
    }
    14 => {
    kind = env.fix::<u32>(m + 16);
    __pc = 13;
    }
    15 => {
    o = env.fix::<u32>(a + 16);
    __pc = 14;
    }
    _ => { break; }
    }
    }
}

pub fn g008d5b00_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
