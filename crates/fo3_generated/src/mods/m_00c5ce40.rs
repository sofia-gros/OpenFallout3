pub fn g00c5ce40_m_PopFrontNode_0(env: &mut Env, this_: u32) -> i32 {
    let mut pList: u32 = 0;
    let mut pNode2: u32 = 0;
    let mut result2: i32 = 0;
    let mut v2: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result2;
    __pc = 0;
    }
    2 => {
    let __t1 = v2;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (192 as i64)) as u32), __t1);
    __pc = 1;
    }
    3 => {
    v2 = env.fix::<i32>((env.ptr_add((this_ as u32), (172 as i64)) as u32));
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<i32>((env.ptr_add((this_ as u32), (192 as i64)) as u32)) as i32) == (0 as i32)) { 3 } else { 1 };
    }
    5 => {
    result2 = env.fix::<i32>(pNode2);
    __pc = 4;
    }
    6 => {
    let __t2 = env.fix::<i32>((env.fix::<i32>(pList) as u32));
    env.set_fix::<i32>(pList, __t2);
    __pc = 5;
    }
    7 => {
    pNode2 = (((env.fix::<i32>(pList) as i32) + (8 as i32)) as u32);
    __pc = 6;
    }
    8 => {
    pList = (env.ptr_add((this_ as u32), (192 as i64)) as u32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
