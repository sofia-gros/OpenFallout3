pub fn g00a35900_m_FUN_00a35900_0(env: &mut Env, this_: u32, usIndex: u16, aParam1: i32, aParam2: i32, aParam3: i32, aParam4: i32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u32>(this_ + 52) + ((usIndex as u32) * 52));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
