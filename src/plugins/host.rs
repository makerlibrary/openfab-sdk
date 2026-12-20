// sdk/src/host_bindings.rs (gated behind `#[cfg(feature = "host")]`)
pub mod estimator {
    wasmtime::component::bindgen!({
        path: "wit",
        world: "estimator-plugin",
    });
}

pub mod converter {
    wasmtime::component::bindgen!({
        path: "wit",
        world: "converter-plugin",
    });
}


pub mod sanitizer {
    wasmtime::component::bindgen!({
        path: "wit",
        world: "sanitizer-plugin",
    });
}

pub mod openfilament_source {
    wasmtime::component::bindgen!({
        path: "wit",
        world: "openfilament-source-plugin",
    });
}

pub mod device_catalog {
    wasmtime::component::bindgen!({
        path: "wit",
        world: "device-model-plugin",
    });
}