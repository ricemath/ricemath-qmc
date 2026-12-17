import re
fs = ("README.md docs/ada.md docs/c-api.md docs/excel.md docs/matlab.md docs/pages/functions.md "
      "docs/pages/under-construction.md docs/perl.md fortran/README.md go/README.md python/README.md "
      "wasm/js/README.md").split()
for f in fs:
    a = open(f).read().split('\n')
    assert a[2].startswith('<<<<<<<') and a[4] == '=======' and a[6].startswith('>>>>>>>'), f
    x = a[3].split(' | ')
    y = a[5].split(' | ')
    xr = [i for i in x if i not in y]
    yr = [i for i in y if i not in x]
    print(f, len(xr), len(yr), [i[:12] for i in xr], [i[:14] for i in yr])
    rx = [i for i in x if i.startswith('[R')]
    assert len(rx) == 1
    out = [rx[0] if i.startswith('[R') else i for i in y]
    a[2:7] = [' | '.join(out)]
    open(f, 'w').write('\n'.join(a))
p = 'tools/check_pages.py'
s = open(p).read()
s = re.sub(r'<<<<<<< HEAD\n.*?\n=======\n.*?\n>>>>>>> origin/dev-001\n',
           '         "r/README.md", "cobol/README.md", "docs/*.md",\n', s, flags=re.S)
open(p, 'w').write(s)
