pub fn g00d54da0_m_FUN_00d54da0_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>(this_ + 16, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
