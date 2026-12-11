pub fn g00886770_m_FUN_00886770_0(env: &mut Env, this_: u32, a: i8) -> i8 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (1 as i8);
    __pc = 0;
    }
    2 => {
    let __t1 = a;
    env.set_fix::<i8>(env.ptr_add((this_ as u32), (36 as i64)), __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
