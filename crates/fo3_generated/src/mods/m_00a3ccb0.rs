pub fn g00a3ccb0_m_FUN_00a3ccb0_0(env: &mut Env, this_: u32, keys: u32, numKeys: u32, type_: i32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = type_;
    env.set_fix::<i32>(this_ + 16, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = numKeys;
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = keys;
    env.set_fix::<u32>(this_ + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.cell::<u8>(1, ((type_ as u32) * 1) as usize);
    env.set_fix::<u8>(this_ + 20, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 as u8);
    env.set_fix::<u8>(this_ + 20, __t5);
    __pc = 0;
    }
    6 => {
    let __t6 = 0;
    env.set_fix::<i32>(this_ + 16, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t8);
    __pc = 7;
    }
    9 => {
    __pc = if (((keys != PTR_NULL) && (numKeys != 0)) && (type_ != 0)) { 4 } else { 8 };
    }
    _ => { break; }
    }
    }
}
