pub fn g00a872d0_m_ResetRecordSelection_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = false;
    env.set_fix::<bool>(this_ + 204, __t1);
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 200) as u32)) { 6 } else { 1 };
    }
    4 => {
    let __t2 = true;
    env.set_fix::<bool>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 8, __t2);
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u32>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 4) != 0) { 4 } else { 2 };
    }
    6 => {
    let __t3 = false;
    env.set_fix::<bool>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 16, __t3);
    __pc = 5;
    }
    7 => {
    i = (1 as u32);
    __pc = 3;
    }
    8 => {
    let __t4 = (env.fix::<u16>(env.fix::<u32>(this_ + 184) + 64) as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 196) + ((0 as u32) * 20)) + 12, __t4);
    __pc = 7;
    }
    9 => {
    let __t5 = true;
    env.set_fix::<bool>((env.fix::<u32>(this_ + 196) + ((0 as u32) * 20)) + 16, __t5);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
