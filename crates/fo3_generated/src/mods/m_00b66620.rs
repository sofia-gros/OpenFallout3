pub fn g00b66620_m_FUN_00b66620_0(env: &mut Env, this_: u32, value: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (if ((value as i32) != (3 as i32)) { 3 } else { 0 });
    env.set_fix::<i32>(this_ + 216, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
