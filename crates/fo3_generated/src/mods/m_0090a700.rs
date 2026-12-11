pub fn g0090a700_fn_1(env: &mut Env, p: u32) -> bool {
    let mut r: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    __pc = if (r != PTR_NULL) { 5 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(r + 4);
    r = __t1;
    __pc = 2;
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if (r == env.obj_base(184, 8)) { 4 } else { 3 };
    }
    6 => {
    r = g0090a700_vdisp_2(env, p);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0090a700_m_FUN_0090a700_0(env: &mut Env, this_: u32, h: u32) -> u32 {
    let mut o: u32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 7;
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
    return p;
    __pc = 1;
    }
    3 => {
    __pc = if ((p != PTR_NULL) && (((env.fix::<u32>(p + 16) as u32) & (env.fix::<u32>(this_ + 4) as u32)) != 0)) { 2 } else { 1 };
    }
    4 => {
    p = (if g0090a700_fn_1(env, (o as u32)) { o } else { (0 as u32) });
    __pc = 3;
    }
    5 => {
    __pc = if (o != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    o = env.fix::<u32>(h + 12);
    __pc = 5;
    }
    7 => {
    __pc = if (h != PTR_NULL) { 6 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0090a700_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
