pub fn g009e8000_m_FUN_009e8000_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>((this_ + 48) + 12);
    env.set_fix::<f32>(out + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>((this_ + 48) + 8);
    env.set_fix::<f32>(out + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>((this_ + 48) + 4);
    env.set_fix::<f32>(out + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>((this_ + 48) + 0);
    env.set_fix::<f32>(out + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
