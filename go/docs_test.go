package qmc

import (
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// docsRepo reads a document of the repository; the test skips outside a clone.
func docsRepo(t *testing.T, rel string) string {
	t.Helper()
	return string(repoFile(t, rel))
}

type documentedExample struct {
	name, code, output string
}

func markedExamples(t *testing.T, source string) []documentedExample {
	t.Helper()
	pattern := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n((?:.*?\n)??)\}`)
	var examples []documentedExample
	for _, match := range pattern.FindAllStringSubmatch(source, -1) {
		_, body, marked := strings.Cut(match[2], "\t// docs:start\n")
		if !marked {
			continue
		}
		code, rest, ended := strings.Cut(body, "\t// docs:end\n")
		_, output, hasOutput := strings.Cut(rest, "\t// Output:\n")
		if !ended || !hasOutput {
			t.Fatalf("%s: missing docs:end or Output", match[1])
		}
		code = strings.ReplaceAll(code, "\n\t", "\n")
		code = strings.TrimPrefix(code, "\t")
		output = strings.ReplaceAll(output, "\t// ", "")
		examples = append(examples, documentedExample{match[1], code, output})
	}
	if len(examples) != 2 {
		t.Fatalf("found %d marked examples, want 2", len(examples))
	}
	return examples
}

func docsExampleMismatch(doc string, examples []documentedExample) error {
	var expected strings.Builder
	for _, example := range examples {
		if !strings.Contains(doc, "```go\n"+example.code+"```\n") {
			return fmt.Errorf("docs/go.md: missing Go block for %s", example.name)
		}
		expected.WriteString(example.output)
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, ok := strings.Cut(doc, marker)
	if !ok {
		return fmt.Errorf("docs/go.md: missing expected output block")
	}
	actual, _, closed := strings.Cut(after, "```\n")
	if !closed {
		return fmt.Errorf("docs/go.md: unclosed expected output block")
	}
	want := strings.Split(expected.String(), "\n")
	got := strings.Split(actual, "\n")
	firstLine := strings.Count(before+marker, "\n") + 1
	for i := 0; i < len(want) || i < len(got); i++ {
		w, g := "<missing>", "<missing>"
		if i < len(want) {
			w = want[i]
		}
		if i < len(got) {
			g = got[i]
		}
		if w != g {
			return fmt.Errorf("docs/go.md:%d: output got %q, want %q", firstLine+i, g, w)
		}
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := docsRepo(t, "docs/go.md")
	examples := markedExamples(t, docsRead(t, "example_test.go"))
	if err := docsExampleMismatch(doc, examples); err != nil {
		t.Fatal(err)
	}
	t.Run("changed output names the line", func(t *testing.T) {
		output := examples[0].output
		changed := strings.Replace(doc, "```text\n"+output, "```text\nchanged\n", 1)
		err := docsExampleMismatch(changed, examples)
		before, _, _ := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n```text\n")
		line := strings.Count(before, "\n") + 3
		if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("docs/go.md:%d:", line)) {
			t.Fatalf("changed output should report line %d, got %v", line, err)
		}
	})
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docsRepo(t, "docs/go.md")
	for rustName, function := range rustFunctionPorts() {
		name := runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md: missing Go function %s (%s)", name, rustName)
		}
	}
}
