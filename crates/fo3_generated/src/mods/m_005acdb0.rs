pub fn g005acdb0_m_FUN_005acdb0_0(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = a;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (8 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as u8);
    env.set_fix::<u8>((this_ as u32), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
