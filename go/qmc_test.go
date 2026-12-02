package qmc

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-qmc-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "version = ") {
			if strings.TrimPrefix(line, "version = ") != fmt.Sprintf("%q", Version) {
				t.Fatalf("version mismatch: %s", line)
			}
			return
		}
	}
	t.Fatal("Cargo version not found")
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "base", Reason: "x"}
	mismatch := &LengthMismatchError{Name: "generator", Expected: 3, Got: 2}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrLengthMismatch, "invalid input base: x"},
		{mismatch, ErrLengthMismatch, ErrInvalidInput, "length of generator is 2, it must be 3"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("other")) {
			t.Fatal("wrong error identity")
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("Error() = %q", tc.err.Error())
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("invalid input fields lost")
	}
	var gotMismatch *LengthMismatchError
	if !errors.As(fmt.Errorf("wrapped: %w", mismatch), &gotMismatch) || *gotMismatch != *mismatch {
		t.Fatal("length mismatch fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for name, count := range map[string]int{"cases": 12, "discrepancy": 48, "discrepancy_f32": 48, "integers": 3926, "points": 11979, "points_f32": 11979, "sets": 770} {
		t.Run(name, func(t *testing.T) {
			path := "../tests/fixtures/" + name + ".tsv"
			table, err := fixture.Read(path)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != count {
				t.Fatalf("rows = %d, want %d", len(table.Rows), count)
			}
			data, err := os.ReadFile(path) //nolint:gosec // Fixture paths are supplied by local tests, not external input.
			if err != nil {
				t.Fatal(err)
			}
			for _, line := range strings.Split(string(data), "\n") {
				if strings.HasPrefix(line, "#") {
					continue
				}
				if !reflect.DeepEqual(table.Columns, strings.Split(line, "\t")) {
					t.Fatal("header mismatch")
				}
				break
			}
			for i, col := range table.Columns {
				if table.Col(col) != i {
					t.Fatalf("column %q missing", col)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("absent column found")
			}
		})
	}
}

func TestFixtureMalformed(t *testing.T) {
	for _, text := range []string{"", "a\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		path := filepath.Join(t.TempDir(), "bad.tsv")
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("malformed table accepted")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing.tsv")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "0.125"} {
		value, ok, err := fixture.Float(field)
		if err != nil || ok != (field != "-") {
			t.Fatalf("Float(%q): %v", field, err)
		}
		switch field {
		case "nan":
			if !math.IsNaN(value) {
				t.Fatal("expected NaN")
			}
		case "inf":
			if !math.IsInf(value, 1) {
				t.Fatal("expected positive infinity")
			}
		case "-inf":
			if !math.IsInf(value, -1) {
				t.Fatal("expected negative infinity")
			}
		case "0.125":
			if value != 0.125 {
				t.Fatal("wrong finite value")
			}
		}
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid number accepted")
	}
	values, err := fixture.Floats("0.125;0.25", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{0.125, 0.25}) {
		t.Fatalf("Floats: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list accepted incorrectly")
	}
	for _, field := range []string{"bad", "1,-"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatal("bad list accepted")
		}
	}
}
