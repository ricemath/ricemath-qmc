# Copies the merged Languages line (README.md line 3) into the r and cobol READMEs.
line = open('README.md').read().split('\n')[2]
for f in ('r/README.md', 'cobol/README.md'):
    a = open(f).read().split('\n')
    a[2] = line
    open(f, 'w').write('\n'.join(a))
