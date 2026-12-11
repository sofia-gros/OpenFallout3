pub fn g00799390_m_FUN_00799390_0(env: &mut Env, this_: u32, a0: i32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((a0 as i32) != (env.fix::<i32>(this_ + 136) as i32))) as i32);
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((a0 as i32) == (env.fix::<i32>(this_ + 132) as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
