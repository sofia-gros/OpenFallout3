pub fn g004051a0_fn_0(env: &mut Env) -> () {
    let mut node: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 2;
    }
    2 => {
    __pc = if ((node != PTR_NULL) && (env.fix::<u32>(node + 0) != PTR_NULL)) { 3 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    node = (env.obj_base(55, 1) as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g004051a0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
