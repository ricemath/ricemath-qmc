package qmc

import (
	"errors"
	"fmt"
)

// ErrInvalidInput identifies an input outside its domain.
var ErrInvalidInput = errors.New("invalid input")

// ErrLengthMismatch identifies slices with incompatible lengths.
var ErrLengthMismatch = errors.New("length mismatch")

// InvalidInputError describes an input outside its domain.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// LengthMismatchError describes a slice with the wrong length.
type LengthMismatchError struct {
	Name          string
	Expected, Got int
}

func (e *LengthMismatchError) Error() string {
	return fmt.Sprintf("length of %s is %d, it must be %d", e.Name, e.Got, e.Expected)
}

// Is reports whether target is ErrLengthMismatch.
func (e *LengthMismatchError) Is(target error) bool { return target == ErrLengthMismatch }
