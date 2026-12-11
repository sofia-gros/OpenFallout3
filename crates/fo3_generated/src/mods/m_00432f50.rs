pub fn g00432f50_fn_0(env: &mut Env) -> u32 {
    let mut owner: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (owner != PTR_NULL) { env.fix::<u32>(owner + 404) } else { (0 as u32) });
    __pc = 0;
    }
    2 => {
    owner = (env.gptr(39) as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
