pub fn g00ead0d0_fn_0(env: &mut Env, pHead: u32) -> u32 {
    let mut pNode: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00ead0d0_fn_0(env, pNode);
    __pc = 0;
    }
    2 => {
    return pNode;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(pNode + 28) as i32) != (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    return (0 as u32);
    __pc = 3;
    }
    5 => {
    __pc = if (pNode == 0) { 4 } else { 3 };
    }
    6 => {
    pNode = env.fix::<u32>(pHead + 24);
    __pc = 5;
    }
    7 => {
    return (0 as u32);
    __pc = 6;
    }
    8 => {
    __pc = if (pHead == 0) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
