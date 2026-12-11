pub fn g008c03b0_m_UpdateFromPair_0(env: &mut Env, this_: u32, afPair: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(env.ptr_add((afPair as u32), (((1 as i64)) * 4)));
    env.set_fix::<i32>(((this_ + 4) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>((afPair as u32));
    env.set_fix::<i32>(((this_ + 0) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((env.fix::<bool>(this_ + 28) || ((env.fix::<f32>(this_ + 0) as f64) != (env.fix::<f32>(afPair + ((0 as u32) * 4)) as f64))) || ((env.fix::<f32>(this_ + 4) as f64) != (env.fix::<f32>(afPair + ((1 as u32) * 4)) as f64)));
    env.set_fix::<bool>(this_ + 28, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
