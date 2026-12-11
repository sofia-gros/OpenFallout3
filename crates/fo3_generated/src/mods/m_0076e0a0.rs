pub fn g0076e0a0_m_FUN_0076e0a0_0(env: &mut Env, this_: u32) -> bool {
    let mut r: bool = false;
    let mut member: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = true;
    r = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>((env.ptr_add((member as u32), (148 as i64)) as u32)) as i32) != (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    __pc = if (member != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    member = env.fix::<u32>((env.ptr_add((this_ as u32), (480 as i64)) as u32));
    __pc = 4;
    }
    6 => {
    r = false;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}
