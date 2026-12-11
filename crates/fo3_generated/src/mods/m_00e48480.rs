pub fn g00e48480_fn_0(env: &mut Env, dst: u32, val: u8) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>((dst as u32)) as u32) | ((val as u32) as u32));
    env.set_fix::<u32>((dst as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>((dst as u32), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
