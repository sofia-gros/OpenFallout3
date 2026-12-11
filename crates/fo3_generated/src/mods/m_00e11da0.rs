pub fn g00e11da0_m_FUN_00e11da0_0(env: &mut Env, this_: u32, value: i32) -> () {
    let mut pNode: u32 = 0;
    let mut next: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (next != PTR_NULL) { 3 } else { 0 };
    }
    2 => {
    let __t1 = env.fix::<u32>(((next as u32) as u32));
    next = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = value;
    env.set_fix::<i32>((env.ptr_add((next as u32), (68 as i64)) as u32), __t2);
    __pc = 2;
    }
    4 => {
    next = pNode;
    __pc = 3;
    }
    5 => {
    __pc = if (pNode != PTR_NULL) { 4 } else { 0 };
    }
    6 => {
    pNode = env.fix::<u32>((env.ptr_add((this_ as u32), (20 as i64)) as u32));
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
