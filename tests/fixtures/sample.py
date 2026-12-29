import math


class Scale:
    factor = 2


def rounded(value):
    return math.ceil(value)


def total(value):
    return rounded(value) * Scale.factor
