pub fn g00df7210_m_FUN_00df7210_0(env: &mut Env, this_: u32, out: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return out;
    __pc = 0;
    }
    2 => {
    let __t1 = ((((env.fix::<i32>(env.fix::<u32>(this_ + 16) + 20) as i32) > (0 as i32))) as i8);
    env.set_fix::<i8>(out, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
