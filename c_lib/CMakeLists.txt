cmake_minimum_required(VERSION 3.15)
project(c_add C)

add_library(c_add_static STATIC add.c)
set_target_properties(c_add_static PROPERTIES OUTPUT_NAME c_add)

add_library(c_add_shared SHARED add.c)
set_target_properties(c_add_shared PROPERTIES OUTPUT_NAME c_add)
