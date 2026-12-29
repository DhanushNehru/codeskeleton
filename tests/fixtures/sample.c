#include <math.h>

struct Scale {
    double factor;
};

double rounded(double value) {
    return ceil(value);
}

double total(double value, struct Scale scale) {
    return rounded(value) * scale.factor;
}
