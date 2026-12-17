import re, sys
R_OLD = "[R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r)"
R_NEW = "[R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md)"
for f in sys.argv[1:]:
    t = open(f).read()
    m = re.search(r'<<<<<<< HEAD\n(.*?)=======\n(.*?)>>>>>>> [0-9a-f]+\n', t, re.S)
    theirs = m.group(2).replace(R_OLD, R_NEW)
    open(f, 'w').write(t[:m.start()] + theirs + t[m.end():])
f = 'tools/check_pages.py'
t = open(f).read()
m = re.search(r'<<<<<<< HEAD\n.*?>>>>>>> [0-9a-f]+\n', t, re.S)
new = '''PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "fortran/README.md",
         "r/README.md", "docs/*.md",
         "docs/pages/*.md"]
SPECIAL = ("functions.md", "under-construction.md")
ANCHORS = ["java", "kotlin", "matlab", "csharp", "excel", "php", "swift", "vb"]
'''
open(f, 'w').write(t[:m.start()] + new + t[m.end():])
