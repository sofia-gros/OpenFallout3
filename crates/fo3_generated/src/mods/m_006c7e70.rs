pub fn g006c7e70_m_FUN_006c7e70_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<u32>(this_ + 32) != PTR_NULL) { env.fix::<u32>(env.fix::<u32>(this_ + 32)) } else { (0 as u32) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
