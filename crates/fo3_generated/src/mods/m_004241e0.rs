pub fn g004241e0_m_FUN_004241e0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.obj_base(31, 1) as i32);
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u8);
    env.set_g::<u8>(31, __t1);
    __pc = 1;
    }
    3 => {
    return (((this_ as i32) as i32) + (4 as i32));
    __pc = 2;
    }
    4 => {
    __pc = if (this_ != 0) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
    return 0;
}
