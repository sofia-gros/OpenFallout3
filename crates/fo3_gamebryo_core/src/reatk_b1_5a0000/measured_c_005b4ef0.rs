// ---- 0x005b4ef0: attach-effect factory --------------------------------------
// Trace: null ref -> null. Otherwise construct (ref, f, a, b), resolve the
// ref's form and its context attachment (null when no form), attach with
// (at, s, t, g, c), register with the global registry, return the object.
pub trait FactorySeams {
    fn make_effect(&mut self, ref_: usize, f: f32, a: i32, b: i32) -> usize;
    fn ref_form(&mut self, ref_: usize) -> usize;
    fn form_attachment(&mut self, form: usize) -> usize;
    fn attach(&mut self, obj: usize, at: usize, s: u32, t: u32, g: f32, c: i32);
    fn registry_register(&mut self, obj: usize);
}

// 0x005b4ef0
pub fn attach_effect_factory<S: FactorySeams>(
    ref_: usize,
    f: f32,
    a: i32,
    s: u32,
    t: u32,
    g: f32,
    c: i32,
    b: i32,
    seams: &mut S,
) -> usize {
    let mut o = 0usize;
    if ref_ != 0 {
        o = seams.make_effect(ref_, f, a, b);
        let form = seams.ref_form(ref_);
        let at = if form != 0 { seams.form_attachment(form) } else { 0 };
        seams.attach(o, at, s, t, g, c);
        seams.registry_register(o);
    }
    o
}

