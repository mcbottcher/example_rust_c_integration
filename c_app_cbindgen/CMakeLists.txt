cmake_minimum_required(VERSION 3.15)
project(c_app_cbindgen C)

# Build c_lib
add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../c_lib ${CMAKE_CURRENT_BINARY_DIR}/c_lib)

# Build rust_lib via cargo (also runs cbindgen via build.rs)
set(RUST_LIB_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../rust_lib)
set(RUST_LIB_OUTPUT ${RUST_LIB_DIR}/target/debug/librust_lib.a)
set(RUST_HEADER_OUTPUT ${RUST_LIB_DIR}/include/rust_lib.h)

add_custom_command(
    OUTPUT ${RUST_LIB_OUTPUT} ${RUST_HEADER_OUTPUT}
    COMMAND cargo build
    WORKING_DIRECTORY ${RUST_LIB_DIR}
    COMMENT "Building Rust library and generating C header via cbindgen"
)

add_custom_target(rust_lib_build ALL DEPENDS ${RUST_LIB_OUTPUT} ${RUST_HEADER_OUTPUT})

add_library(rust_lib STATIC IMPORTED GLOBAL)
set_target_properties(rust_lib PROPERTIES IMPORTED_LOCATION ${RUST_LIB_OUTPUT})
add_dependencies(rust_lib rust_lib_build)

# Main executable
add_executable(c_app_cbindgen main.c)
target_include_directories(c_app_cbindgen PRIVATE
    ${CMAKE_CURRENT_SOURCE_DIR}/../c_lib
    ${RUST_LIB_DIR}/include
)
target_link_libraries(c_app_cbindgen PRIVATE c_add_static rust_lib)
