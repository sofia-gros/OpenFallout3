pub fn g00c8d0d0_m_GetNodeCount_0(env: &mut Env, this_: u32) -> i32 {
    let mut count: i32 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return count;
    __pc = 0;
    }
    2 => {
    __pc = if ((node != PTR_NULL) && (env.fix::<i32>(node) != 0)) { 4 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>((env.ptr_add((node as u32), (4 as i64)) as u32));
    node = __t1;
    __pc = 2;
    }
    4 => {
    count = ((count) + 1);
    __pc = 3;
    }
    5 => {
    node = (env.ptr_add((this_ as u32), (20 as i64)) as u32);
    __pc = 2;
    }
    6 => {
    count = 0;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
