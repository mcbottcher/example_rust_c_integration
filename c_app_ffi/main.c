#include <stdio.h>
#include "c_lib_ffi.h"

int main(void) {
    int32_t a = 5, b = 6;

    int32_t result = ffi_add(a, b);

    printf("ffi_add(%d, %d) = %d\n", a, b, result);

    return 0;
}
