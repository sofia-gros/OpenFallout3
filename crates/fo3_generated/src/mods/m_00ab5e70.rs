pub fn g00ab5e70_m_FUN_00ab5e70_0(env: &mut Env, this_: u32, a: u32, b: i32) -> () {
    let mut i: u32 = 0;
    let mut n: u32 = 0;
    let mut r: i32 = 0;
    let mut s: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (env.fix::<u16>(a + 166) as u32)) { 10 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    let __t1 = b;
    env.set_fix::<i32>(env.fix::<u32>(s + 188) + 16, __t1);
    __pc = 1;
    }
    5 => {
    __pc = if ((s != PTR_NULL) && (env.fix::<u32>(s + 188) != PTR_NULL)) { 4 } else { 1 };
    }
    6 => {
    s = g00ab5e70_vdisp_2(env, n);
    __pc = 5;
    }
    7 => {
    __pc = if (r != 0) { 3 } else { 6 };
    }
    8 => {
    r = g00ab5e70_vdisp_3(env, n);
    __pc = 7;
    }
    9 => {
    __pc = if (n != PTR_NULL) { 8 } else { 1 };
    }
    10 => {
    n = env.fix::<u32>(env.fix::<u32>(a + 160) + ((i as u32) * 4));
    __pc = 9;
    }
    11 => {
    i = (0 as u32);
    __pc = 2;
    }
    12 => {
    return;
    __pc = 11;
    }
    13 => {
    __pc = if (!(b != 0)) { 12 } else { 11 };
    }
    14 => {
    return;
    __pc = 13;
    }
    15 => {
    __pc = if (!(a != PTR_NULL)) { 14 } else { 13 };
    }
    _ => { break; }
    }
    }
}

pub fn g00ab5e70_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00ab5e70_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00ab5e70_vdisp_3(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
