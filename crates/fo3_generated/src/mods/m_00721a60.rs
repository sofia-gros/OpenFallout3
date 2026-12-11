pub fn g00721a60_m_FUN_00721a60_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>(env.fix::<u32>(this_ + 96) + 680, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<u32>(this_ + 96) != PTR_NULL) && (!(env.fix::<u32>(env.fix::<u32>(this_ + 96) + 40) != 0))) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
