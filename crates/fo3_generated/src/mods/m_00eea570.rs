pub fn g00eea570_m_FUN_00eea570_0(env: &mut Env, this_: u32, value: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i32>(this_ + 40, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
