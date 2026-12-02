// Package fixture reads the shared reference tables without changing tolerances.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table contains column names and tab-separated data rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a table, ignoring comment lines and rejecting inconsistent rows.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Fixture paths are supplied by local tests, not external input.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	if len(data) == 0 {
		return nil, fmt.Errorf("fixture %s has no header", path)
	}
	var records [][]string
	for _, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		row := strings.Split(strings.TrimSuffix(line, "\r"), "\t")
		if len(records) > 0 && len(row) != len(records[0]) {
			return nil, fmt.Errorf("fixture %s row %d: wrong field count", path, len(records)+1)
		}
		records = append(records, row)
	}
	if len(records) == 0 {
		return nil, fmt.Errorf("fixture %s has no header", path)
	}
	return &Table{Columns: records[0], Rows: records[1:]}, nil
}

// Col returns the index of name, or -1 if absent.
func (t *Table) Col(name string) int {
	for i, col := range t.Columns {
		if col == name {
			return i
		}
	}
	return -1
}

// Float parses a number, with ok false for the missing marker "-".
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list, or returns no values for "-".
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		value, err := strconv.ParseFloat(item, 64)
		if err != nil {
			return nil, fmt.Errorf("fixture list item %d: %w", i, err)
		}
		values[i] = value
	}
	return values, nil
}
