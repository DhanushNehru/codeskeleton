import java.lang.Math;

class Scale {
    static double rounded(double value) {
        return Math.ceil(value);
    }

    static double total(double value) {
        return rounded(value) * 2;
    }
}
