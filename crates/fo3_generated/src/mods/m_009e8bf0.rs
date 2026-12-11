pub fn g009e8bf0_fn_0(env: &mut Env, pArray: u32, val: f32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(pArray + 4) as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (env.x87_sub((env.fix::<f32>((env.fix::<u32>(pArray + 0) + ((i as u32) * 16)) + 12) as f64), (val as f64)) as f32);
    env.set_fix::<f32>((env.fix::<u32>(pArray + 0) + ((i as u32) * 16)) + 12, __t1);
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
