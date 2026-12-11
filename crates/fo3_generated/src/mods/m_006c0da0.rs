pub fn g006c0da0_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((((env.g::<u32>(75) as u32) & ((!1) as u32)) as u32) | (2 as u32));
    env.set_g::<u32>(75, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
