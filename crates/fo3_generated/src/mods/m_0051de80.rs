pub fn g0051de80_fn_0(env: &mut Env, enabled: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.g::<u32>(33) as u32) | (16 as u32));
    env.set_g::<u32>(33, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.g::<u32>(33) as u32) & ((!16 as u32) as u32));
    env.set_g::<u32>(33, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if enabled { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
