cmake_minimum_required(VERSION 3.10)
project(example_four C)

set(RUST_LIB_DIR ${CMAKE_CURRENT_SOURCE_DIR}/adder-rust)
set(RUST_LIB_OUT ${RUST_LIB_DIR}/target/release/libadder.a)

add_custom_command(
    OUTPUT ${RUST_LIB_OUT}
    COMMAND cargo build --release
    WORKING_DIRECTORY ${RUST_LIB_DIR}
    DEPENDS ${RUST_LIB_DIR}/src/lib.rs ${RUST_LIB_DIR}/Cargo.toml
    COMMENT "Building Rust adder library"
)

add_custom_target(adder_rust_build DEPENDS ${RUST_LIB_OUT})

add_executable(example_four main.c)
add_dependencies(example_four adder_rust_build)
target_include_directories(example_four PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(example_four ${RUST_LIB_OUT} pthread dl m)
