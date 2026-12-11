pub fn g006a26e0_fn_0(env: &mut Env, arg: u32, mut node: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (node != PTR_NULL) { 4 } else { 0 };
    }
    2 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(node + 0) != PTR_NULL) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
}

pub fn g006a26e0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
