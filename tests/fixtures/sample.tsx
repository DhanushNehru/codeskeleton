import { ceil } from "./math";

class Scale {
  static factor: number = 2;
}

function rounded(value: number): number {
  return ceil(value);
}

function total(value: number) {
  return <span>{rounded(value) * Scale.factor}</span>;
}
