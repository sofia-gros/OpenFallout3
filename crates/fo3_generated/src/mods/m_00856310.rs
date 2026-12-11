pub fn g00856310_m_DecodeToOutput_0(env: &mut Env, this_: u32, mut output: u32) -> () {
    let mut i: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (8 as u32)) { 7 } else { 0 };
    }
    3 => {
    env.set_fix::<u32>(this_ + 8, env.ptr_add(env.fix::<u32>(this_ + 8), 1));
    __pc = 1;
    }
    4 => {
    output = env.ptr_add(output, 4);
    __pc = 3;
    }
    5 => {
    let __t1 = env.fix::<u8>(((this_ + 16) + ((env.fix::<u8>(env.fix::<u32>(this_ + 8)) as u32) * 2)) + 1);
    env.set_fix::<u8>((output as u32), __t1);
    __pc = 4;
    }
    6 => {
    output = env.ptr_add(output, 4);
    __pc = 5;
    }
    7 => {
    let __t2 = env.fix::<u8>(((this_ + 16) + ((env.fix::<u8>(env.fix::<u32>(this_ + 8)) as u32) * 2)) + 0);
    env.set_fix::<u8>((output as u32), __t2);
    __pc = 6;
    }
    8 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
