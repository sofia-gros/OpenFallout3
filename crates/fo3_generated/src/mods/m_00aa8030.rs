pub fn g00aa8030_m_FrustumPlaneSet_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (63 as u32);
    env.set_fix::<u32>(this_ + 96, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00aa8030_m_FUN_00aa8030_0(env: &mut Env, this_: u32, elements: u32, count: i32) -> () {
    let mut index: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    index = ((index) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((index as u32) < ((count as u32) as u32)) { 3 } else { 0 };
    }
    3 => {
    let __t1: u32 = env.alloc(100);
    g00aa8030_m_FrustumPlaneSet_1(env, __t1);
    let _ = __t1;
    __pc = 1;
    }
    4 => {
    index = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
