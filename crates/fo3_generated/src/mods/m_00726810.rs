pub fn g00726810_m_FUN_00726810_0(env: &mut Env, this_: u32) -> i8 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    return ((((env.fix::<i32>(env.fix::<u32>(this_ + 8) + 8) as i32) != (0 as i32))) as i8);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 8) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    __pc = if (this_ != PTR_NULL) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
