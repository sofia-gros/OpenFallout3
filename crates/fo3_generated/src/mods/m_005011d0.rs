pub fn g005011d0_m_Parent_1(env: &mut Env, this_: u32, type_: u32) -> u32 {
    let mut parent: u32 = 0;
    let mut bit: u8 = 0;
    let mut __pc: u32 = 6;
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
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (!(((env.fix::<u8>(this_ + 78) as u8) & (bit as u8)) != 0)) { 2 } else { 1 };
    }
    4 => {
    bit = (((1 as u32) << ((type_) as u32)) as u8);
    __pc = 3;
    }
    5 => {
    __pc = if ((parent != PTR_NULL) && ((type_ as u32) <= (5 as u32))) { 4 } else { 1 };
    }
    6 => {
    parent = env.fix::<u32>(this_ + 112);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g005011d0_m_FUN_005011d0_0(env: &mut Env, this_: u32, type_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g005011d0_m_Parent_1(env, this_, type_);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
