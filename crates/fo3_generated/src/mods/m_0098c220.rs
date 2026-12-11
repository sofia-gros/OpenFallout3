pub fn g0098c220_fn_0(env: &mut Env, result: u32, first: u32, second: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>((first as u32) + ((48 as u32) * 4)) as u32) < (env.fix::<u32>((second as u32) + ((48 as u32) * 4)) as u32));
    env.set_fix::<bool>(result, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
