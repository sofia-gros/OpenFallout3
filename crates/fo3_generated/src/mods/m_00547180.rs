pub fn g00547180_m_FUN_00547180_0(env: &mut Env, this_: u32, value: u32) -> () {
    let mut node: u32 = 0;
    let mut __pc: u32 = 5;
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
    5 => {
    node = (this_ + 72);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00547180_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
