pub fn g009e3370_m_FUN_009e3370_0(env: &mut Env, this_: u32, s: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(s + 12);
    env.set_fix::<f32>((this_ + 32) + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(s + 8);
    env.set_fix::<f32>((this_ + 32) + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(s + 4);
    env.set_fix::<f32>((this_ + 32) + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(s + 0);
    env.set_fix::<f32>((this_ + 32) + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
