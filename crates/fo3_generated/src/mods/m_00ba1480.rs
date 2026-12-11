pub fn g00ba1480_fn_0(env: &mut Env, mut x: f32, y: f32) -> f32 {
    let mut a: f32 = 0.0;
    let mut fScaleB: f32 = 0.0;
    let mut fScaleC: f32 = 0.0;
    let mut fScaleD: f32 = 0.0;
    let mut fRadiusSq: f32 = 0.0;
    let mut fCosAngle: f32 = 0.0;
    let mut dCosTerm: f64 = 0.0;
    let mut fSinAngle: f32 = 0.0;
    let mut q: f32 = 0.0;
    let mut dNumerator: f64 = 0.0;
    let mut fExpTerm: f32 = 0.0;
    let mut fExpResult: f32 = 0.0;
    let mut __pc: u32 = 21;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_mul((fExpTerm as f64), (q as f64)) as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = (((q as f64) * (env.g::<f64>(7) as f64)) as f32);
    q = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((x as f64) < (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = fExpResult;
    fExpTerm = __t2;
    __pc = 3;
    }
    5 => {
    fExpResult = (((fExpTerm as f64)).exp() as f32);
    __pc = 4;
    }
    6 => {
    fExpTerm = (env.x87_mul(env.x87_mul((-(fRadiusSq as f64)), (fScaleD as f64)), (fScaleD as f64)) as f32);
    __pc = 5;
    }
    7 => {
    let __t3 = (((dNumerator as f64) / ((((((fRadiusSq as f64) as f64) * (fRadiusSq as f64)) as f64) * (fRadiusSq as f64)) as f64)) as f32);
    q = __t3;
    __pc = 6;
    }
    8 => {
    dNumerator = (((((q as f64) as f64) * ((((x as f64) as f64) * (x as f64)) as f64)) as f64) * (fScaleB as f64));
    __pc = 7;
    }
    9 => {
    let __t4 = (((q as f64)).exp() as f32);
    q = __t4;
    __pc = 8;
    }
    10 => {
    q = (((env.g::<f64>(6) as f64) / ((((fRadiusSq as f64) as f64) * ((((fScaleC as f64) as f64) * (fScaleC as f64)) as f64)) as f64)) as f32);
    __pc = 9;
    }
    11 => {
    let __t5 = 0.0f32;
    x = __t5;
    __pc = 10;
    }
    12 => {
    __pc = if ((x as f64) < (env.g::<f64>(5) as f64)) { 11 } else { 10 };
    }
    13 => {
    let __t6 = (((env.x87_mul((fSinAngle as f64), (y as f64)) as f64) + (dCosTerm as f64)) as f32);
    x = __t6;
    __pc = 12;
    }
    14 => {
    fSinAngle = (((a as f64)).sin() as f32);
    __pc = 13;
    }
    15 => {
    dCosTerm = env.x87_mul((fCosAngle as f64), (x as f64));
    __pc = 14;
    }
    16 => {
    fCosAngle = (((a as f64)).cos() as f32);
    __pc = 15;
    }
    17 => {
    fRadiusSq = (env.x87_add(env.x87_mul((x as f64), (x as f64)), env.x87_mul((y as f64), (y as f64))) as f32);
    __pc = 16;
    }
    18 => {
    fScaleD = ((((fScaleC as f64) as f64) / (env.g::<f64>(4) as f64)) as f32);
    __pc = 17;
    }
    19 => {
    fScaleC = ((((((env.g::<f32>(10) as f64) as f64) * (env.g::<f32>(10) as f64)) as f64) / (env.g::<f64>(3) as f64)) as f32);
    __pc = 18;
    }
    20 => {
    fScaleB = ((((env.g::<f32>(8) as f64) as f64) / (env.g::<f64>(2) as f64)) as f32);
    __pc = 19;
    }
    21 => {
    a = ((((((env.g::<f32>(9) as f64) as f64) * (env.g::<f64>(0) as f64)) as f64) / (env.g::<f64>(1) as f64)) as f32);
    __pc = 20;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
