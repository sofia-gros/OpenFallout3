pub fn g00dd4b10_m_AssignFromSource_0(env: &mut Env, this_: u32, pSource: u32) -> () {
    let mut src: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(src + ((5 as u32) * 4));
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (28 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>(src + ((4 as u32) * 4));
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (24 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>(src + ((3 as u32) * 4));
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (20 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<u32>(src + ((2 as u32) * 4));
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (16 as i64)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<u32>(src + ((1 as u32) * 4));
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (12 as i64)) as u32), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<u32>(src + ((0 as u32) * 4));
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (8 as i64)) as u32), __t6);
    __pc = 5;
    }
    7 => {
    src = (pSource as u32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
