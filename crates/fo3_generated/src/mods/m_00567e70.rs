pub fn g00567e70_m_Find_1(env: &mut Env, this_: u32, value: u32) -> u32 {
    let mut node: u32 = 0;
    let mut __pc: u32 = 6;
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
    __pc = if (node != PTR_NULL) { 5 } else { 1 };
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
    __pc = if ((env.fix::<u32>(node + 8) as u32) == (value as u32)) { 4 } else { 3 };
    }
    6 => {
    node = (this_ + 4);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00567e70_m_FUN_00567e70_0(env: &mut Env, this_: u32, value: u32) -> u32 {
    let mut node: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (env.ptr_add((node as u32), (-((4 as i64)))) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (node != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    node = g00567e70_m_Find_1(env, this_, value);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
