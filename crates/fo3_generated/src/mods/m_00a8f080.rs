pub fn g00a8f080_m_SetValues_0(env: &mut Env, this_: u32, aiValue: i32, aiOther: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = aiOther;
    env.set_fix::<i32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = aiValue;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
