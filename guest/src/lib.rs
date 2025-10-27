wit_bindgen::generate!({
    path: "../wit/world.wit",
    world: "guest-world",
});

struct GuestWorldImpl;

impl Guest for GuestWorldImpl {
    fn start() -> u32 {
        let something = my_namespace::my_package::my_interface::foo();
        something * 2
    }
}

export!(GuestWorldImpl);
