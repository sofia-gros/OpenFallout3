pub fn g00ba1380_m_FUN_00ba1380_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>(env.fix::<u32>(this_ + 0) + 140, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
