pub fn g00ce9c40_fn_0(env: &mut Env, obj: u32) -> u32 {
    let mut inner: u32 = 0;
    let mut t: i32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.ptr_add((inner as u32), ((if ((t as i32) <= (8 as i32)) { 32 } else { 80 }) as i64)) as u32);
    __pc = 0;
    }
    2 => {
    t = g00ce9c40_vdisp_1(env, inner);
    __pc = 1;
    }
    3 => {
    inner = env.fix::<u32>(obj + 12);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00ce9c40_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
