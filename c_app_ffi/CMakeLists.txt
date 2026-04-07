cmake_minimum_required(VERSION 3.15)
project(c_app_ffi C)

add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../c_lib_ffi ${CMAKE_CURRENT_BINARY_DIR}/c_lib_ffi)

add_executable(c_app_ffi main.c)
target_link_libraries(c_app_ffi PRIVATE c_lib_ffi)
