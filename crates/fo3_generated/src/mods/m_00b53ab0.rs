pub fn g00b53ab0_m_FUN_00b53ab0_0(env: &mut Env, this_: u32, a: u32, b: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<i32>(a + 188) != 0) { env.fix::<i32>(this_ + 112) } else { env.fix::<i32>(this_ + 108) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
