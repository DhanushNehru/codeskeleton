package sample

import "math"

type (
	Count int
	Scale struct {
		Factor float64
	}
)

func rounded(value float64) float64 {
	return math.Ceil(value)
}

func total(value float64, scale Scale) float64 {
	return rounded(value) * scale.Factor
}
