pub fn g00e44c70_m_InitOnce_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u8>(((this_ as u32) + ((12 as u32) * 1))) as i32) | (1 as i32)) as u8);
    env.set_fix::<u8>(((this_ as u32) + ((12 as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (!(((env.fix::<u8>((this_ as u32) + ((12 as u32) * 1)) as i32) & (1 as i32)) != 0)) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00e44c70_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
