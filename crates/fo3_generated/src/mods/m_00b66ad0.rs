pub fn g00b66ad0_m_FUN_00b66ad0_0(env: &mut Env, this_: u32, a1: i32, mut target: u32) -> () {
    let mut t: u32 = 0;
    let mut base: u32 = 0;
    let mut cur: u32 = 0;
    let mut i: i32 = 0;
    let mut slot: u32 = 0;
    let mut obj: u32 = 0;
    let mut j: i32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(env.fix::<u32>(base + ((0 as u32) * 4))) != 0) { 1 } else { 0 };
    }
    3 => {
    j = ((j) + 1);
    p = env.ptr_add(p, 4);
    let _ = env.ptr_add(p, 4);
    __pc = 4;
    }
    4 => {
    __pc = if ((j as i32) < (6 as i32)) { 5 } else { 2 };
    }
    5 => {
    __pc = 3;
    }
    6 => {
    p = base;
    __pc = 4;
    }
    7 => {
    j = 0;
    __pc = 6;
    }
    8 => {
    __pc = if ((base != 0) && (t != 0)) { 7 } else { 0 };
    }
    9 => {
    i = ((i) + 1);
    __pc = 10;
    }
    10 => {
    __pc = if ((i as i32) < (6 as i32)) { 17 } else { 8 };
    }
    11 => {
    cur = env.ptr_add(cur, 4);
    __pc = 9;
    }
    12 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(slot, __t1);
    __pc = 11;
    }
    13 => {
    __pc = 12;
    }
    14 => {
    __pc = if ((({ let __v = env.fix::<i32>((obj + 4)) - 1; env.set_fix::<i32>((obj + 4), __v); __v }) as i32) == (0 as i32)) { 13 } else { 12 };
    }
    15 => {
    __pc = if (obj != 0) { 14 } else { 11 };
    }
    16 => {
    obj = env.fix::<u32>(slot);
    __pc = 15;
    }
    17 => {
    slot = env.fix::<u32>(cur);
    __pc = 16;
    }
    18 => {
    i = 0;
    __pc = 10;
    }
    19 => {
    cur = base;
    __pc = 18;
    }
    20 => {
    base = (this_ + 172);
    __pc = 19;
    }
    21 => {
    t = target;
    __pc = 20;
    }
    22 => {
    let __t2 = env.fix::<u32>(this_ + 164);
    target = __t2;
    __pc = 21;
    }
    23 => {
    __pc = if (target == 0) { 22 } else { 21 };
    }
    _ => { break; }
    }
    }
}

pub fn g00b66ad0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00b66ad0_vdisp_2(env: &mut Env, obj: u32, a0: i32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00b66ad0_vdisp_3(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
