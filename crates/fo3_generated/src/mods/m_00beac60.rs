pub fn g00beac60_m_FUN_00beac60_0(env: &mut Env, this_: u32, trait_: i32) -> bool {
    let mut node: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if ((node != PTR_NULL) && (env.fix::<u32>(node + 0) != PTR_NULL)) { 5 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if (((env.fix::<i32>(env.fix::<u32>(node + 0) + 16) as i32) == (trait_ as i32)) && (env.fix::<u32>(env.fix::<u32>(node + 0) + 20) == this_)) { 4 } else { 2 };
    }
    6 => {
    node = env.obj_base(327, 8);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
