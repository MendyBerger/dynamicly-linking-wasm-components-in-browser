wit_bindgen::generate!({
    path: "../wit/world.wit",
    world: "host-world",
});

struct HostWorldImpl;

impl crate::exports::my_namespace::my_package::my_interface::Guest for HostWorldImpl {
    fn foo() -> u32 {
        42
    }
}

export!(HostWorldImpl);
