pub fn g00bbda40_m_FUN_00bbda40_0(env: &mut Env, this_: u32, a: f32, b: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = b;
    env.set_fix::<f32>(this_ + 80, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<f32>(this_ + 76, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
