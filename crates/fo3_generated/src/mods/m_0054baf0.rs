pub fn g0054baf0_m_FUN_0054baf0_0(env: &mut Env, this_: u32, index: u32, value: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>((env.fix::<u32>(this_ + 56) + ((index as u32) * 16)) + 8, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (((index as u32) < (env.fix::<u32>(this_ + 52) as u32)) && (env.fix::<u32>(this_ + 56) != PTR_NULL)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
