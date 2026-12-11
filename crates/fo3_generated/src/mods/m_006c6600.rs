pub fn g006c6600_m_FUN_006c6600_0(env: &mut Env, this_: u32, value: u32) -> u32 {
    let mut node: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return node;
    __pc = 0;
    }
    2 => {
    __pc = if (node != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = node;
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 4;
    }
    6 => {
    __pc = if (value == env.fix::<u32>(node + 0)) { 5 } else { 3 };
    }
    7 => {
    __pc = 1;
    }
    8 => {
    __pc = if ((!(env.fix::<u32>(node + 4) != PTR_NULL)) && (!(env.fix::<u32>(node + 0) != PTR_NULL))) { 7 } else { 6 };
    }
    9 => {
    node = (if (this_ != PTR_NULL) { (this_ + 0) } else { (0 as u32) });
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
