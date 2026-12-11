pub fn g00a85580_fn_2(env: &mut Env, pv: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (pv != 0) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a85580_m__FUN_00a85580_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (env.gptr(6) != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00a85580_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a85580_vdisp_3(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
