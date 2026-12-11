pub fn g00a95c80_m_ClampToLODCount_0(env: &mut Env, this_: u32, aiIndex: i32) -> i32 {
    let mut n: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((aiIndex as i32) < (n as i32)) { aiIndex } else { n });
    __pc = 0;
    }
    2 => {
    n = env.fix::<i32>((env.ptr_add((this_ as u32), (40 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    return 0;
    __pc = 2;
    }
    4 => {
    __pc = if ((aiIndex as i32) < (0 as i32)) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
    return 0;
}
