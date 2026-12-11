pub fn g00b466f0_m_FUN_00b466f0__0(env: &mut Env, this_: u32, o: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(env.fix::<u32>(this_ + 44) + 64);
    env.set_fix::<f32>(o, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
