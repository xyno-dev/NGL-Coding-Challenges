mod ocaml_api {
    use ocaml_interop::{OCamlFloat, OCamlInt, ocaml};
    ocaml! {
        pub fn ml_grad_iterator(acc: OCamlFloat, grad: OCamlFloat, step: OCamlFloat, iter: OCamlInt) -> OCamlFloat;
    }
}

fn sin(x: f32) -> f32 {
    use ocaml_interop::{BoxRoot, OCamlFloat, OCamlInt, OCamlRuntime, ToOCaml};
    OCamlRuntime::with_domain_lock(|cr| {
        let x = x / 360.0 * 2.0 * std::f32::consts::PI;
        let acc: f64 = 0.0;
        let grad: f64 = 1.0;
        let step: f64 = 0.000001;
        let iter: i64 = (x / 0.000001) as i64;
        let acc_ml: BoxRoot<OCamlFloat> = acc.to_boxroot(cr);
        let grad_ml: BoxRoot<OCamlFloat> = grad.to_boxroot(cr);
        let step_ml: BoxRoot<OCamlFloat> = step.to_boxroot(cr);
        let iter_ml: BoxRoot<OCamlInt> = iter.to_boxroot(cr);
        let sin_ocaml: BoxRoot<OCamlFloat> =
            ocaml_api::ml_grad_iterator(cr, &acc_ml, &grad_ml, &step_ml, &iter_ml);
        let sin_rust: f64 = sin_ocaml.to_rust(cr);
        sin_rust as f32
    })
}

fn main() {
    use ocaml_interop::OCamlRuntime;

    let _guard = OCamlRuntime::init().expect("Failed to initialize OCaml runtime");
    println!("{}", sin(60.0));
}
