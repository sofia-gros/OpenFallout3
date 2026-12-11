pub fn g0061b040_fn_0(env: &mut Env, visible: bool) -> () {
    let mut state: u32 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(node + 48) as u32) | (1 as u32));
    env.set_fix::<u32>(node + 48, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(node + 48) as u32) & ((!1) as u32));
    env.set_fix::<u32>(node + 48, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if (!visible) { 1 } else { 2 };
    }
    4 => {
    node = env.fix::<u32>(env.fix::<u32>(state + 156) + 44);
    __pc = 3;
    }
    5 => {
    __pc = if ((state != PTR_NULL) && (env.fix::<u8>(state + 0) != 0)) { 4 } else { 0 };
    }
    6 => {
    state = (env.gptr(1) as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
