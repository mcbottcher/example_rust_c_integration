cmake_minimum_required(VERSION 3.15)
project(c_app C)

# Build c_lib
add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../c_lib ${CMAKE_CURRENT_BINARY_DIR}/c_lib)

# Build rust_lib via cargo
set(RUST_LIB_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../rust_lib)
set(RUST_LIB_OUTPUT ${RUST_LIB_DIR}/target/debug/librust_lib.a)

add_custom_command(
    OUTPUT ${RUST_LIB_OUTPUT}
    COMMAND cargo build
    WORKING_DIRECTORY ${RUST_LIB_DIR}
    COMMENT "Building Rust library"
)

add_custom_target(rust_lib_build ALL DEPENDS ${RUST_LIB_OUTPUT})

add_library(rust_lib STATIC IMPORTED GLOBAL)
set_target_properties(rust_lib PROPERTIES IMPORTED_LOCATION ${RUST_LIB_OUTPUT})
add_dependencies(rust_lib rust_lib_build)

# Main executable
add_executable(c_app main.c)
target_include_directories(c_app PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/../c_lib)
target_link_libraries(c_app PRIVATE c_add_static rust_lib)
