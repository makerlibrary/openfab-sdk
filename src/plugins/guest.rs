// sdk/src/guest_bindings.rs (gated behind `#[cfg(feature = "guest")]`)
pub mod openfilament_source_guest {
    wit_bindgen::generate!({
        path: "wit",
        world: "openfilament-source-plugin",
    });
}
