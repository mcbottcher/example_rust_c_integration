#include <stdio.h>
#include <stdint.h>
#include "add.h"

extern int32_t rust_add(int32_t a, int32_t b);

int main(void) {
    int32_t a = 5, b = 6;

    int32_t c_result = c_add(a, b);
    int32_t rust_result = rust_add(a, b);

    printf("c_add(%d, %d) = %d\n", a, b, c_result);
    printf("rust_add(%d, %d) = %d\n", a, b, rust_result);

    return 0;
}
