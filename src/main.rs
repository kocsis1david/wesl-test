fn main() {
    let compiler = wesl::Wesl::new("./shaders");
    let res = compiler.compile(&"package::main".parse().unwrap());

    match res {
        Ok(_) => {
            println!("ok")
        }
        Err(err) => {
            println!("{:?}", err);
        }
    }
}
