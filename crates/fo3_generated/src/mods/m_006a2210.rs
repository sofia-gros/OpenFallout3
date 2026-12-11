pub fn g006a2210_fn_0(env: &mut Env, mut node: u32, arg: u32) -> () {
    let mut __pc: u32 = 2;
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
    __pc = if (node != PTR_NULL) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    return;
    __pc = 3;
    }
    5 => {
    __pc = if ((!(env.fix::<u32>(node + 4) != PTR_NULL)) && (!(env.fix::<u32>(node + 0) != PTR_NULL))) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
}

pub fn g006a2210_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
