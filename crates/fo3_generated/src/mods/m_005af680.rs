pub fn g005af680_m_FUN_005af680_0(env: &mut Env, this_: u32) -> () {
    let mut node: u32 = 0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 12, __t3);
    __pc = 2;
    }
    4 => {
    __pc = if (node != PTR_NULL) { 7 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    let __t4 = env.fix::<u32>(node + 0);
    node = __t4;
    __pc = 5;
    }
    7 => {
    current = node;
    __pc = 6;
    }
    8 => {
    node = env.fix::<u32>(this_ + 4);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g005af680_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
