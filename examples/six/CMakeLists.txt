cmake_minimum_required(VERSION 3.10)
project(example_six C)

set(FFI_LIB_DIR ${CMAKE_CURRENT_SOURCE_DIR}/adder-ffi)
set(FFI_LIB_OUT ${FFI_LIB_DIR}/target/release/libadder_ffi.a)

add_custom_command(
    OUTPUT ${FFI_LIB_OUT}
    COMMAND cargo build --release
    WORKING_DIRECTORY ${FFI_LIB_DIR}
    DEPENDS ${FFI_LIB_DIR}/src/lib.rs
            ${FFI_LIB_DIR}/Cargo.toml
            ${CMAKE_CURRENT_SOURCE_DIR}/adder-rust/src/lib.rs
            ${CMAKE_CURRENT_SOURCE_DIR}/adder-rust/Cargo.toml
    COMMENT "Building Rust adder-ffi wrapper library"
)

add_custom_target(adder_ffi_build DEPENDS ${FFI_LIB_OUT})

add_executable(example_six main.c)
add_dependencies(example_six adder_ffi_build)
target_include_directories(example_six PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(example_six ${FFI_LIB_OUT} pthread dl m)
