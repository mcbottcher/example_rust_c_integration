#include <stdio.h>
#include "adder.h"

int main(void) {
    int32_t result = add(5, 6);
    printf("5 + 6 = %d\n", result);
    return 0;
}
