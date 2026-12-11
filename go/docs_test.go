package qmc

import (
	"fmt"
	"io/fs"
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

func goReadme(t *testing.T) string { return docsRead(t, "README.md") }

func TestGoReadmeSections(t *testing.T) {
	doc := goReadme(t)
	last := -1
	heads := []string{
		"# qmc\n",
		"[![Go Reference](https://pkg.go.dev/badge/ricemath.com/qmc.svg)](https://pkg.go.dev/ricemath.com/qmc)",
		"## Install\n", "## Example\n", "## Functions\n", "## Errors\n",
		"## Accuracy\n", "## Versions\n", "## Documentation\n", "## Licence\n",
	}
	for _, h := range heads {
		i := strings.Index(doc, h)
		if i < 0 || i <= last {
			t.Fatalf("README.md: section %q missing or out of order", h)
		}
		last = i
	}
}

// readmeOutputLine returns the line number of the first line of the text block.
func readmeOutputLine(doc string) int {
	before, _, _ := strings.Cut(doc, "```text\n")
	return strings.Count(before, "\n") + 2
}

// readmeExampleMismatch compares the go and text blocks of the README with example.
func readmeExampleMismatch(doc string, example documentedExample) error {
	_, after, _ := strings.Cut(doc, "## Example\n")
	_, goBlock, ok := strings.Cut(after, "```go\n")
	if !ok {
		return fmt.Errorf("README.md: missing go block")
	}
	goBlock, rest, _ := strings.Cut(goBlock, "```\n")
	_, body, ok := strings.Cut(goBlock, "func main() {\n")
	if !ok {
		return fmt.Errorf("README.md: missing func main")
	}
	body = strings.TrimSuffix(body, "}\n")
	body = strings.ReplaceAll(body, "\n\t", "\n")
	body = strings.TrimPrefix(body, "\t")
	if body != example.code {
		return fmt.Errorf("README.md: go block differs from the example code")
	}
	_, out, ok := strings.Cut(rest, "```text\n")
	if !ok {
		return fmt.Errorf("README.md: missing text block")
	}
	out, _, _ = strings.Cut(out, "```\n")
	want := strings.Split(example.output, "\n")
	got := strings.Split(out, "\n")
	line := readmeOutputLine(doc)
	for i := 0; i < len(want) || i < len(got); i++ {
		w, g := "<missing>", "<missing>"
		if i < len(want) {
			w = want[i]
		}
		if i < len(got) {
			g = got[i]
		}
		if w != g {
			return fmt.Errorf("README.md:%d: output got %q, want %q", line+i, g, w)
		}
	}
	return nil
}

func TestGoReadmeHoldsTheExample(t *testing.T) {
	doc := goReadme(t)
	examples := markedExamples(t, docsRead(t, "example_test.go"))
	if err := readmeExampleMismatch(doc, examples[0]); err != nil {
		t.Fatal(err)
	}
	t.Run("changed output names the line", func(t *testing.T) {
		changed := strings.Replace(doc, "```text\n"+examples[0].output, "```text\nchanged\n", 1)
		err := readmeExampleMismatch(changed, examples[0])
		want := fmt.Sprintf("README.md:%d:", readmeOutputLine(doc))
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Fatalf("want error at %s, got %v", want, err)
		}
	})
}

func TestGoDocumentLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(docsRead(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(filepath.Clean(target)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestGoChangelogTopVersion(t *testing.T) {
	doc := docsRead(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md top version %v, want %s", m, Version)
	}
	if !strings.Contains(doc, "go/v<version>") {
		t.Fatal("CHANGELOG.md: missing tag form go/v<version>")
	}
}

func TestGoFilesHaveNoReplaceLine(t *testing.T) {
	module := "ricemath.com" + "/qmc"
	old := "github.com/ricemath/ricemath-qmc" + "-rust/go"
	root := os.DirFS(".")
	err := fs.WalkDir(root, ".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		data, rerr := fs.ReadFile(root, path)
		if rerr != nil {
			return rerr
		}
		text := string(data)
		if strings.Contains(text, old) || strings.Contains(text, "replace "+module) {
			t.Errorf("%s: names a replace line or the old path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
