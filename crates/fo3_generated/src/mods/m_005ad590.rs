pub fn g005ad590_m_FUN_005ad590_0(env: &mut Env, this_: u32, source: u32) -> u32 {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i32>((env.ptr_add(source, (4 as i64)) as u32));
    env.set_fix::<i32>(this_ + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<u8>(source + ((3 as u32) * 1));
    env.set_fix::<u8>(this_ + 3, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<u8>(source + ((2 as u32) * 1));
    env.set_fix::<u8>(this_ + 2, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<u8>(source + ((1 as u32) * 1));
    env.set_fix::<u8>(this_ + 1, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<u8>(source + ((0 as u32) * 1));
    env.set_fix::<u8>(this_ + 0, __t5);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
