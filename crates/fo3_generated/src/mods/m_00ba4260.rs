pub fn g00ba4260_m_FUN_00ba4260_0(env: &mut Env, this_: u32, value: u8) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u8>(((((this_ as i32) as i32) + (92 as i32)) as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
