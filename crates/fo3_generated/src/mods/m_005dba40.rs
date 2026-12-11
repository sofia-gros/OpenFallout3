pub fn g005dba40_m_FUN_005dba40_0(env: &mut Env, this_: u32, a: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<i32>(a + 8) as i32) == (env.fix::<i32>(this_ + 8308) as i32))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
