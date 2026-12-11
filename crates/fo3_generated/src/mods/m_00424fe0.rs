pub fn g00424fe0_fn_1(env: &mut Env, obj: u32) -> bool {
    let mut n: u32 = 0;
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
    let __t1 = env.fix::<u32>(n + 4);
    n = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (n != PTR_NULL) { 5 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if (n == env.obj_base(74, 8)) { 4 } else { 2 };
    }
    6 => {
    n = g00424fe0_vdisp_2(env, obj);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00424fe0_fn_0(env: &mut Env, holder: u32) -> u32 {
    let mut obj: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if g00424fe0_fn_1(env, obj) { obj } else { (0 as u32) });
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (!(obj != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    obj = env.fix::<u32>(holder + 28);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00424fe0_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
