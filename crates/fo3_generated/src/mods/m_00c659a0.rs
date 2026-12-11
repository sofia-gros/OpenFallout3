pub fn g00c659a0_m_FUN_00c659a0_0(env: &mut Env, this_: u32) -> bool {
    let mut status: u32 = 0;
    let mut kind: u32 = 0;
    let mut __pc: u32 = 5;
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
    return (((kind as u32) == (6 as u32)) || ((kind as u32) == (7 as u32)));
    __pc = 1;
    }
    3 => {
    kind = ((if (status != PTR_NULL) { (env.fix::<u8>(status + ((216 as u32) * 1)) as i32) } else { 6 }) as u32);
    __pc = 2;
    }
    4 => {
    status = env.fix::<u32>(env.fix::<u32>(this_ + 16) + 8);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 16) != PTR_NULL) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
