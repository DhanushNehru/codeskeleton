import { ceil } from "./math";

class Scale {
  static factor = 2;
}

function rounded(value) {
  return ceil(value);
}

function total(value) {
  return rounded(value) * Scale.factor;
}
