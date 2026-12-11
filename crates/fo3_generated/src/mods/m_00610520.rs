pub fn g00610520_fn_0(env: &mut Env) -> () {
    let mut node: u32 = 0;
    let mut item: u32 = 0;
    let mut object: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = env.fix::<u32>(node + 4);
    node = __t2;
    __pc = 2;
    }
    2 => {
    __pc = if (node != PTR_NULL) { 7 } else { 0 };
    }
    3 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(env.fix::<u32>(env.fix::<u32>(object + 172) + 12) + 4, __t1);
    __pc = 1;
    }
    4 => {
    __pc = if (object != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    object = env.fix::<u32>(item + 8);
    __pc = 4;
    }
    6 => {
    __pc = if ((item != PTR_NULL) && (!env.fix::<bool>(item + 24))) { 5 } else { 1 };
    }
    7 => {
    item = env.fix::<u32>(node + 0);
    __pc = 6;
    }
    8 => {
    node = (env.obj_base(157, 1) as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
