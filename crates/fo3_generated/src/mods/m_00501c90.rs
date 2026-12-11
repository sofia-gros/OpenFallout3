pub fn g00501c90_m_OtherParent_1(env: &mut Env, this_: u32, type_: u32) -> u32 {
    let mut parent: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return parent;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    parent = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((parent != PTR_NULL) && (!(((env.fix::<u16>(((this_ + 78) as u32)) as i32) & ((((1 as u32) << ((type_) as u32)) as u8) as i32)) != 0))) { 2 } else { 1 };
    }
    4 => {
    parent = env.fix::<u32>(this_ + 112);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00501c90_m_HasParentFlag_3(env: &mut Env, this_: u32, type_: u32) -> bool {
    let mut bit: u8 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return ((((env.fix::<u8>(this_ + 78) as u8) & (bit as u8)) as i32) != (0 as i32));
    __pc = 1;
    }
    3 => {
    bit = (((1 as u32) << ((type_) as u32)) as u8);
    __pc = 2;
    }
    4 => {
    __pc = if ((type_ as u32) <= (5 as u32)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00501c90_m_Parent_2(env: &mut Env, this_: u32, type_: u32) -> u32 {
    let mut parent: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return parent;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    parent = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((parent != PTR_NULL) && (!g00501c90_m_HasParentFlag_3(env, this_, type_))) { 2 } else { 1 };
    }
    4 => {
    parent = env.fix::<u32>(this_ + 112);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00501c90_m_FUN_00501c90_0(env: &mut Env, this_: u32) -> u32 {
    let mut node: u32 = 0;
    let mut result: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (result != PTR_NULL) { result } else { env.gptr(14) });
    __pc = 0;
    }
    2 => {
    result = env.fix::<u32>(node + 120);
    __pc = 1;
    }
    3 => {
    __pc = if (g00501c90_m_Parent_2(env, node, (1 as u32)) != PTR_NULL) { 6 } else { 2 };
    }
    4 => {
    let __t1 = g00501c90_m_OtherParent_1(env, node, (1 as u32));
    node = __t1;
    __pc = 3;
    }
    5 => {
    __pc = 2;
    }
    6 => {
    __pc = if (!(env.fix::<u32>(node + 112) != PTR_NULL)) { 5 } else { 4 };
    }
    7 => {
    node = this_;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
