pub fn g0050f840_fn_0(env: &mut Env, obj: u32, a2: u32, a3: u32, out: u32) -> bool {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    env.print(Str::Global(302), env.fix::<f64>(out));
    __pc = 1;
    }
    3 => {
    __pc = if ((env.obj_base(301, 593) + ((592 as u32) * 593)) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(out, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if (((obj != PTR_NULL) && g0050f840_vdisp_1(env, obj)) && g0050f840_vdisp_2(env, obj, 1)) { 4 } else { 3 };
    }
    6 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(out, __t2);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0050f840_vdisp_1(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g0050f840_vdisp_2(env: &mut Env, obj: u32, a0: i32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
