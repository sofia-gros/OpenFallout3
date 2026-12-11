pub fn g0078e9b0_fn_0(env: &mut Env, param1: i32, param2: i32) -> () {
    let mut holder: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g0078e9b0_vdisp_1(env, env.fix::<u32>(env.fix::<u32>(holder + 4) + ((param2 as u32) * 4)));
    __pc = 0;
    }
    2 => {
    holder = (param1 as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g0078e9b0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
