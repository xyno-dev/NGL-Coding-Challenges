use ocaml_interop_dune_builder::DuneBuilder;

fn main() {
    let ocaml_callable_dir = "ocaml/bin";

    println!("cargo:rerun-if-changed={}/main.ml", ocaml_callable_dir);
    println!("cargo:rerun-if-changed={}/dune", ocaml_callable_dir);
    println!("cargo:rustc-link-arg=-no-pie");

    let dune_builder = DuneBuilder::new(ocaml_callable_dir);
    let objects = dune_builder.build("main.exe.o");

    let mut build = cc::Build::new();
    for object in objects {
        build.object(object);
    }

    build.compile("callable_ocaml");
}
