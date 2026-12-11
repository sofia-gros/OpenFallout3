pub fn g00dd4b70_m_FUN_00dd4b70_0(env: &mut Env, this_: u32, value: u8) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u8>((env.ptr_add(this_, (100 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = value;
    env.set_fix::<u8>((env.ptr_add(this_, (28 as i64)) as u32), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
