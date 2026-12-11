pub fn g0073b390_m_FUN_0073b390_0(env: &mut Env, this_: u32, a: i8) -> i8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((env.fix::<i8>(this_ + 396) as i8) & (a as i8)) as i32) != (0 as i32))) as i8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
