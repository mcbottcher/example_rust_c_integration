cmake_minimum_required(VERSION 3.10)
project(adder C)

add_library(adder STATIC adder.c)

install(TARGETS adder DESTINATION .)
install(FILES adder.h DESTINATION .)
