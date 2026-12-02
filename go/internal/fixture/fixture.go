// Package fixture reads the shared reference tables without changing tolerances.
package fixture

import (
	"encoding/csv"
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
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	reader := csv.NewReader(strings.NewReader(string(data)))
	reader.Comma, reader.Comment = '\t', '#'
	reader.LazyQuotes = true
	reader.FieldsPerRecord = -1
	records, err := reader.ReadAll()
	if err != nil {
		return nil, fmt.Errorf("parse fixture: %w", err)
	}
	if len(records) == 0 {
		return nil, fmt.Errorf("fixture %s has no header", path)
	}
	for i, row := range records[1:] {
		if len(row) != len(records[0]) {
			return nil, fmt.Errorf("fixture %s row %d: got %d fields, want %d", path, i+2, len(row), len(records[0]))
		}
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
