package qmc

import (
	"fmt"
	"io/fs"
	"os"
	"os/exec"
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
		"# qmc, for Go\n", "**Languages:**",
		"[![Go Reference](https://pkg.go.dev/badge/ricemath.com/qmc.svg)](https://pkg.go.dev/ricemath.com/qmc)",
		"## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n", "## Number types\n",
		"## Accuracy\n", "## Release notes\n", "## Help\n", "## Technical notes\n",
	}
	for _, h := range heads {
		i := strings.Index(doc, h)
		if i < 0 || i <= last {
			t.Fatalf("README.md: section %q missing or out of order", h)
		}
		last = i
	}
	if !strings.Contains(doc, "<!-- user-page -->") {
		t.Fatal("README.md: missing the user-page marker")
	}
}

// readmeBlock is a go block of the README with the text block after it.
type readmeBlock struct {
	code, output string
	line         int
}

func readmeBlocks(doc string) []readmeBlock {
	// Line-at-a-time, so the fence anchor is the leading ^ only (badRegexp).
	pattern := regexp.MustCompile("(?m)^( *)```go\n((?:.*\n)*?) *```\n\n *```text\n((?:.*\n)*?) *```\n")
	found := pattern.FindAllStringSubmatchIndex(doc, -1)
	blocks := make([]readmeBlock, 0, len(found))
	for _, m := range found {
		indent := doc[m[2]:m[3]]
		strip := func(text string) string {
			split := strings.Split(text, "\n")
			lines := make([]string, 0, len(split))
			for _, l := range split {
				lines = append(lines, strings.TrimPrefix(l, indent))
			}
			return strings.Join(lines, "\n")
		}
		blocks = append(blocks, readmeBlock{
			code:   strip(doc[m[4]:m[5]]),
			output: strip(doc[m[6]:m[7]]),
			line:   strings.Count(doc[:m[0]], "\n") + 1,
		})
	}
	return blocks
}

// runGoProgram runs source as a main program that uses this module and returns its output.
func runGoProgram(t *testing.T, source string) string {
	t.Helper()
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module docsrun\n\ngo 1.24\n\nrequire ricemath.com/qmc v0.0.0\n\nrepl" + "ace ricemath.com" + "/qmc => " + root + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": source} {
		writeErr := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600)
		if writeErr != nil {
			t.Fatal(writeErr)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

// TestGoReadmeExamplesRun runs each example block of the README and compares its output.
func TestGoReadmeExamplesRun(t *testing.T) {
	blocks := readmeBlocks(goReadme(t))
	if len(blocks) < 40 {
		t.Fatalf("found %d example blocks, want at least 40", len(blocks))
	}
	var fragments []readmeBlock
	for _, b := range blocks {
		if strings.Contains(b.code, "package main") {
			if got := runGoProgram(t, b.code); got != b.output {
				t.Errorf("README.md:%d: output got %q, want %q", b.line, got, b.output)
			}
		} else {
			fragments = append(fragments, b)
		}
	}
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\t\"math/big\"\n\n\tqmc \"ricemath.com/qmc\"\n)\n\n")
	src.WriteString("var _ = errors.Is\nvar _ = math.Pi\nvar _ = big.NewInt\nvar _ = qmc.MaxDimension\n\n")
	for i, b := range fragments {
		fmt.Fprintf(&src, "func example%d() {\n%s}\n\n", i, b.code)
	}
	src.WriteString("func main() {\n")
	for i := range fragments {
		fmt.Fprintf(&src, "\tfmt.Println(\"@@%d\")\n\texample%d()\n", i, i)
	}
	src.WriteString("}\n")
	parts := strings.Split(runGoProgram(t, src.String()), "@@")
	if len(parts) != len(fragments)+1 {
		t.Fatalf("got %d outputs, want %d", len(parts)-1, len(fragments))
	}
	for i, b := range fragments {
		_, got, _ := strings.Cut(parts[i+1], "\n")
		if got != b.output {
			t.Errorf("README.md:%d: output got %q, want %q", b.line, got, b.output)
		}
	}
}

func TestGoDocumentLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		doc := docsRead(t, name)
		// Line-at-a-time, so the fence anchor is the leading ^ only (badRegexp).
		prose := regexp.MustCompile("(?m)^ *```(?:.*\n)+? *```").ReplaceAllString(doc, "")
		prose = regexp.MustCompile("`[^`\n]*`").ReplaceAllString(prose, "")
		for _, m := range link.FindAllStringSubmatch(prose, -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if anchor, ok := strings.CutPrefix(target, "#"); ok {
				if !regexp.MustCompile("(?mi)^#+ `?" + regexp.QuoteMeta(anchor) + "`?$").MatchString(doc) {
					t.Errorf("%s: anchor %q has no heading", name, target)
				}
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
