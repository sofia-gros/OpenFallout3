pub fn g00c2b9b0_m_FUN_00c2b9b0_0(env: &mut Env, this_: u32, fValue: f32) -> () {
    let mut pMember: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = fValue;
    env.set_fix::<f32>((env.ptr_add((pMember as u32), (32 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    pMember = env.fix::<u32>((env.ptr_add((this_ as u32), (60 as i64)) as u32));
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
