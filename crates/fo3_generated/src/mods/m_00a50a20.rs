pub fn g00a50a20_fn_0(env: &mut Env, v: u16) -> i32 {
    let mut z: u16 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((z as u16) == (v as u16))) as i32);
    __pc = 0;
    }
    2 => {
    z = (0 as u16);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
