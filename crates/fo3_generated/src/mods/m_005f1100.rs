pub fn g005f1100_m_FUN_005f1100_0(env: &mut Env, this_: u32, result: u32) -> u32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i32>((this_ + 8396) + 8);
    env.set_fix::<i32>(result + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>((this_ + 8396) + 4);
    env.set_fix::<i32>(result + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<i32>((this_ + 8396) + 0);
    env.set_fix::<i32>(result + 0, __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
