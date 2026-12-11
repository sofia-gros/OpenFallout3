pub fn g008ca920_fn_0(env: &mut Env, self_: u32, arg1: i32, h: u32, idx: u16) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = h;
    env.set_fix::<u32>(self_ + 32, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((idx as i32) == (0 as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
