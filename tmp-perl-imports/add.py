import re
P = 'docs/perl.md'
src = open(P, encoding='utf-8').read().split('\n')
mod = open('perl/lib/Math/RiceMath/Qmc.pm', encoding='utf-8').read()
body = mod.split("<<'FUNCTIONS';\n")[1].split('\nFUNCTIONS')[0]
names = set()
for line in body.split('\n'):
    f = line.split('|')
    if not f[0]:
        continue
    names.add(f[0])
    if ':f' in f[2] or f[3] == 'f':
        names.add(f[0] + '_f32')
out = []
i = 0
changed = []
fence = re.compile(r'^(\s*)```perl\s*$')
while i < len(src):
    m = fence.match(src[i])
    if not m:
        out.append(src[i]); i += 1; continue
    ind = m.group(1)
    j = i + 1
    while src[j] != ind + '```':
        j += 1
    code = src[i + 1:j]
    k = j + 1
    while src[k].strip() == '' or src[k].lstrip().startswith('<!--'):
        k += 1
    has_out = src[k].strip() == '```text'
    text = '\n'.join(code)
    out.append(src[i])
    if has_out and not re.search(r'use\s+Math::RiceMath::Qmc\b', text):
        used = sorted(n for n in names if re.search(r'(?<![\w$@%&>:])' + n + r'(?!\w)', text))
        if used:
            line = ind + 'use Math::RiceMath::Qmc qw(' + ' '.join(used) + ');'
        else:
            line = ind + 'use Math::RiceMath::Qmc;'
        out.append(line)
        changed.append((i + 1, line))
    out.extend(code)
    out.append(src[j])
    i = j + 1
open(P, 'w', encoding='utf-8').write('\n'.join(out))
print(len(changed))
for c in changed:
    print(c[0], c[1])
