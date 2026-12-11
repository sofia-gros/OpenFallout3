pub fn g00a35e90_m_FUN_00a35e90_0(env: &mut Env, this_: u32, ausIndex: u16) -> u32 {
    let mut arr: u32 = 0;
    let mut p: u32 = 0;
    let mut q: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(q + ((2 as u32) * 4));
    __pc = 0;
    }
    2 => {
    q = env.fix::<u32>((env.ptr_add(p, (4 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    p = env.fix::<u32>(arr + ((ausIndex as u32) * 4));
    __pc = 2;
    }
    4 => {
    arr = env.fix::<u32>((env.ptr_add((this_ as u32), (60 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
