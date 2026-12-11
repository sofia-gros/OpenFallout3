pub fn g005d20a0_m_FUN_005d20a0_0(env: &mut Env, this_: u32) -> u32 {
    let mut c: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<i32>(this_ + 36) as i32) + (((((c as i32) * (15 as i32)) as i32) * (4 as i32)) as i32)) as i32) - (60 as i32)) as u32);
    __pc = 0;
    }
    2 => {
    c = (env.fix::<u32>(((this_ + 40) as u32)) as i32);
    __pc = 1;
    }
    3 => {
    return (0 as u32);
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<i32>(this_ + 40) as i32) == (0 as i32)) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
