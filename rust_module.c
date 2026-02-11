#include <linux/module.h>
#include <linux/kernel.h>
#include "rust_module.h"

int soma(int a, int b) {
    return a + b;
}
EXPORT_SYMBOL_GPL(soma);
