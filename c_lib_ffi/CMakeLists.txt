cmake_minimum_required(VERSION 3.15)
project(c_lib_ffi C)

set(CRATE_DIR ${CMAKE_CURRENT_SOURCE_DIR})
file(MAKE_DIRECTORY ${CRATE_DIR}/include)
set(CARGO_OUTPUT ${CRATE_DIR}/target/debug/libc_lib_ffi.a)
set(HEADER_OUTPUT ${CRATE_DIR}/include/c_lib_ffi.h)

add_custom_command(
    OUTPUT ${CARGO_OUTPUT} ${HEADER_OUTPUT}
    COMMAND $ENV{HOME}/.cargo/bin/cargo build
    WORKING_DIRECTORY ${CRATE_DIR}
    COMMENT "Building c_lib_ffi Rust crate and generating C header"
)

add_custom_target(c_lib_ffi_cargo ALL DEPENDS ${CARGO_OUTPUT} ${HEADER_OUTPUT})

add_library(c_lib_ffi STATIC IMPORTED GLOBAL)
set_target_properties(c_lib_ffi PROPERTIES
    IMPORTED_LOCATION ${CARGO_OUTPUT}
    INTERFACE_INCLUDE_DIRECTORIES ${CRATE_DIR}/include
)
add_dependencies(c_lib_ffi c_lib_ffi_cargo)
