cmake_minimum_required(VERSION 3.10)
project(example_five C)

set(RUST_LIB_DIR ${CMAKE_CURRENT_SOURCE_DIR}/adder-rust)
set(RUST_LIB_OUT ${RUST_LIB_DIR}/target/release/libadder.a)
set(ADDER_H ${RUST_LIB_DIR}/adder.h)

add_custom_command(
    OUTPUT ${RUST_LIB_OUT} ${ADDER_H}
    COMMAND cargo build --release
    WORKING_DIRECTORY ${RUST_LIB_DIR}
    DEPENDS ${RUST_LIB_DIR}/src/lib.rs ${RUST_LIB_DIR}/build.rs ${RUST_LIB_DIR}/Cargo.toml
    COMMENT "Building Rust adder library and generating adder.h via cbindgen"
)

add_custom_target(adder_rust_build DEPENDS ${RUST_LIB_OUT} ${ADDER_H})

add_executable(example_five main.c)
add_dependencies(example_five adder_rust_build)
target_include_directories(example_five PRIVATE ${RUST_LIB_DIR})
target_link_libraries(example_five ${RUST_LIB_OUT} pthread dl m)
