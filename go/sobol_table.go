package qmc

// SobolTable stores cumulative directions w_jk = v_j0 XOR ... XOR v_jk
// for a fixed active dimension, using this crate's own Sobol polynomials.
// Directions have units of 2^-64; T selects the float type of table calls.
// Construct with NewSobolTable: the zero value is not an active table.
// Tables are immutable after construction and may be shared by callers.
type SobolTable[T Float] struct {
	directions [][64]uint64
	dim        int
}

// NewSobolTable derives cumulative XOR directions for dim active coordinates.
// Go storage capacity equals dim; point calls may select any nonempty prefix,
// while batches use all dim coordinates. Directions have units of 2^-64.
// Errors: *InvalidInputError "dim" unless dim is 1 through 1000.
func NewSobolTable[T Float](dim int) (*SobolTable[T], error) {
	if dim < 1 || dim > MaxDimension {
		return nil, &InvalidInputError{Name: "dim", Reason: "must be 1 to the maximum dimension and fit the capacity"}
	}
	table := &SobolTable[T]{directions: make([][64]uint64, dim), dim: dim}
	for j := range table.directions {
		var prefix uint64
		for k, value := range &scrambledSobolDirections[j] {
			prefix ^= value
			table.directions[j][k] = prefix
		}
	}
	return table, nil
}
