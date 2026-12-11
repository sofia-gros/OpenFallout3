pub fn g00561500_m_FUN_00561500_0(env: &mut Env, this_: u32) -> u32 {
    let mut eax: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return eax;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.obj_base(0, 0) as u32);
    eax = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (eax == 0) { 2 } else { 1 };
    }
    4 => {
    eax = env.fix::<u32>(this_ + 1228);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
