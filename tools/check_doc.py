#!/usr/bin/env python3
"""Verilite 文档机械校验（FR-TEST-01 / T0-16）。

断言集 23 条 = A 系列 16 条机械项 + K 系列 7 条。
A 系列口径唯一定义处：docs/CHANGELOG.md 附录 A。
K 系列口径唯一定义处：docs/003_tasks.md §18。
检查对象：001_requirement.md / 002_design.md / 003_tasks.md（CHANGELOG 为依据文件）。
仅使用 Python 标准库。任一 FAIL ⇒ 退出码 1。
"""

import collections
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / 'docs'
N1, N2, N3, NC = '001_requirement.md', '002_design.md', '003_tasks.md', 'CHANGELOG.md'

PIPE = re.compile(r'(?<!\\)\|')
FRID = re.compile(r'FR-[A-Z]+-\d{2}')
TASKID = re.compile(r'^T(?:0|1a|1b|2|3|4|X)-\d{2}$')
VER = re.compile(r'\*\*版本\*\*：\s*(v[0-9]+(?:\.[0-9]+)*)')
VER_ALIAS = {'v0.5': 'v0.5.0'}
GIT_TIMEOUT_SECONDS = 20

A_NAMES = ['A1', 'A1 附', 'A2', 'A3', 'A4a', 'A4b', 'A4c', 'A5a', 'A6', 'A6 前置',
           'A7 正向', 'A7 反向', 'A8', 'A9a', 'A10', '验收列只增不减']
K_NAMES = ['K1', 'K2', 'K3', 'K4', 'K5', 'K6', 'K7']
COUNTED = A_NAMES + K_NAMES


def mask(s):
    out, inb = [], False
    for ch in s:
        if ch == '`':
            inb = not inb
            out.append(ch)
        elif ch == '|' and inb:
            out.append('\x00')
        else:
            out.append(ch)
    return ''.join(out)


def cells(s):
    """按未转义竖线切分；保留首尾空串，故 N 列表行返回 N+2 个元素，c[1] 为第一列。"""
    return [c.strip().replace('\x00', '|').replace('\\|', '|') for c in PIPE.split(mask(s))]


def row(s):
    c = cells(s)
    return c[1:-1] if len(c) >= 2 and c[0] == '' and c[-1] == '' else c


def sb(s):
    return s.replace('*', '').strip()


def norm(s):
    return re.sub(r'\s+', '', s.replace('*', '').replace('`', ''))


def unparen(s):
    return re.sub(r'（[^）]*）', '', sb(s)).strip()


def split_kinds(s):
    s = re.sub(r'（[^）]*）', '', sb(s))
    return [x.strip() for x in s.split('/') if x.strip()]


def expand_fr(text):
    out = set()
    for grp in re.split(r'[；;]', text):
        prefix = None
        for tok in re.split(r'[、,，]', grp):
            tok = re.sub(r'（[^）]*）', '', sb(tok)).strip()
            if not tok:
                continue
            m = re.match(r'^(FR-[A-Z]+)-(\d+)(?:~(\d+))?$', tok)
            if m:
                prefix = m.group(1)
                a, b = int(m.group(2)), int(m.group(3) or m.group(2))
                out.update('%s-%02d' % (prefix, k) for k in range(a, b + 1))
                continue
            m = re.match(r'^(\d+)(?:~(\d+))?$', tok)
            if m and prefix:
                a, b = int(m.group(1)), int(m.group(2) or m.group(1))
                out.update('%s-%02d' % (prefix, k) for k in range(a, b + 1))
                continue
            for x in FRID.findall(tok):
                out.add(x)
                prefix = x.rsplit('-', 1)[0]
    return out


def expand_task(text):
    s = sb(text)
    if s in ('—', '-', ''):
        return []
    out = []
    for tok in re.split(r'[、,，]', s):
        tok = sb(tok)
        if not tok:
            continue
        m = re.match(r'^(T(?:0|1a|1b|2|3|4|X))-(\d+)~(?:\1-)?(\d+)$', tok)
        if m:
            p, a, b = m.group(1), int(m.group(2)), int(m.group(3))
            out.extend('%s-%02d' % (p, k) for k in range(a, b + 1))
        else:
            out.append(tok)
    return out


def git(*args):
    try:
        r = subprocess.run(
            ['git'] + list(args),
            cwd=str(ROOT),
            capture_output=True,
            encoding='utf-8',
            errors='replace',
            timeout=GIT_TIMEOUT_SECONDS,
        )
    except FileNotFoundError as exc:
        return 127, '', 'git is unavailable: %s' % exc
    except subprocess.TimeoutExpired:
        return 127, '', 'git timed out after %ds' % GIT_TIMEOUT_SECONDS
    except OSError as exc:
        return 127, '', 'git failed to start: %s (%s)' % (
            exc.strerror or exc, getattr(exc, 'filename', None) or 'git')
    return r.returncode, r.stdout, r.stderr


def ver_of(text):
    m = VER.search(text)
    return m.group(1) if m else None


def nver(v):
    return VER_ALIAS.get(v, v)


class Doc:
    def __init__(self, name):
        self.name = name
        self.raw = (DOCS / name).read_bytes()
        self.text = self.raw.decode('utf-8').replace('\r\n', '\n')
        self.lines = self.text.split('\n')
        self.fence = set()
        self.ranges = {}
        self._scan()

    def _scan(self):
        inb = False
        heads = []
        for i, ln in enumerate(self.lines, 1):
            if ln.strip().startswith('```'):
                inb = not inb
                self.fence.add(i)
                continue
            if inb:
                self.fence.add(i)
                continue
            m = re.match(r'^(#{1,6})\s+(\d+(?:\.\d+)*)[\.\s、]', ln)
            if m:
                heads.append((len(m.group(1)), m.group(2), i))
        for k, (lv, sec, st) in enumerate(heads):
            en = len(self.lines) + 1
            for lv2, _sec2, st2 in heads[k + 1:]:
                if lv2 <= lv:
                    en = st2
                    break
            self.ranges[sec] = (st, en)

    def sec(self, num):
        if num not in self.ranges:
            raise KeyError('%s 无 §%s' % (self.name, num))
        s, e = self.ranges[num]
        return self.lines[s - 1:e - 1]

    def sec_text(self, num):
        return '\n'.join(self.sec(num))

    def tables(self, num=None):
        """返回 [(表头行号, [行号...])]，跳过代码块。"""
        lo, hi = (1, len(self.lines)) if num is None else self.ranges[num]
        out, i = [], lo
        while i < hi:
            if i in self.fence or not self.lines[i - 1].lstrip().startswith('|'):
                i += 1
                continue
            j = i
            while j < hi and j not in self.fence and self.lines[j - 1].lstrip().startswith('|'):
                j += 1
            out.append((i, list(range(i, j))))
            i = j
        return out

    def code_blocks(self):
        out, cur, lang = [], None, ''
        for i, ln in enumerate(self.lines, 1):
            s = ln.strip()
            if s.startswith('```'):
                if cur is None:
                    cur, lang, start = [], s[3:].strip(), i
                else:
                    out.append((lang, start, i, cur))
                    cur = None
            elif cur is not None:
                cur.append(ln)
        return out

    def enums(self):
        """{enum 名: [变体名]}，含单行与多行定义。"""
        out = {}
        for _lang, _a, _b, body in self.code_blocks():
            i = 0
            while i < len(body):
                m = re.match(r'\s*pub enum (\w+)\s*\{(.*)$', body[i])
                if not m:
                    i += 1
                    continue
                name, rest = m.group(1), m.group(2)
                if '}' in rest:
                    inner = rest[:rest.index('}')]
                else:
                    buf = []
                    i += 1
                    while i < len(body) and body[i].strip() != '}':
                        buf.append(body[i])
                        i += 1
                    inner = '\n'.join(buf)
                inner = re.sub(r'//[^\n]*', '', inner)
                variants = []
                depth = 0
                cur = ''
                for ch in inner:
                    if ch in '{([':
                        depth += 1
                    elif ch in '})]':
                        depth -= 1
                    if ch == ',' and depth == 0:
                        variants.append(cur)
                        cur = ''
                    else:
                        cur += ch
                variants.append(cur)
                names = []
                for v in variants:
                    mm = re.match(r'\s*(\w+)', v)
                    if mm:
                        names.append(mm.group(1))
                out[name] = names
                i += 1
        return out

    def structs(self):
        return re.findall(r'pub (?:struct|enum) (\w+)', self.text)


DOC_NAMES = (N1, N2, N3, NC)


def input_errors():
    """点名缺失、不可读或非 UTF-8 的检查对象：这类输入下 23 条断言一条也算不出来。"""
    errors = []
    for name in DOC_NAMES:
        path = DOCS / name
        if not path.is_file():
            errors.append('missing document %s' % path)
            continue
        try:
            raw = path.read_bytes()
        except OSError as exc:
            errors.append('document %s cannot be read: %s' % (path, exc.strerror or exc))
            continue
        try:
            raw.decode('utf-8')
        except UnicodeDecodeError as exc:
            errors.append('document %s is not valid UTF-8 at byte %d (%s)'
                          % (path, exc.start, exc.reason))
    return errors


def require_inputs():
    errors = input_errors()
    if not errors:
        return 0
    for message in errors:
        print('FAIL: %s' % message, file=sys.stderr)
    raise SystemExit(1)


require_inputs()

D1, D2, D3, DC = Doc(N1), Doc(N2), Doc(N3), Doc(NC)
DOCS3 = [D1, D2, D3]


def fr4_rows(doc):
    out = {}
    s, e = doc.ranges['4']
    for i in range(s, e):
        ln = doc.lines[i - 1]
        m = re.match(r'^\|\s*\**\s*(FR-[A-Z]+-\d{2})\s*\**\s*\|', ln)
        if m:
            out[m.group(1)] = (i, cells(ln))
    return out


FR4 = fr4_rows(D1)
NK = D1.enums().get('NodeKind', [])
P0ROWS = []
for _h, rs in D1.tables('7.9'):
    for i in rs:
        c = row(D1.lines[i - 1])
        if len(c) == 3 and re.match(r'^\d+$', sb(c[0])):
            P0ROWS.append((int(sb(c[0])), sb(c[1]), sb(c[2])))
P0NAMES = [n for _i, n, _c in P0ROWS]
P0OPS = [n for _i, n, c in P0ROWS if c == 'P0 运算']
P1OPS = [n for n in NK if n not in P0NAMES and n not in ('Bram', 'Dsp')]
DIAGCODES = D1.enums().get('DiagCode', [])

TASKS = {}
for i, ln in enumerate(D3.lines, 1):
    if not ln.startswith('| **T'):
        continue
    c = cells(ln)
    if len(c) != 8:
        continue
    tid = sb(c[1])
    if not TASKID.match(tid):
        continue
    TASKS[tid] = {'line': i, 'cells': c, 'dep_raw': c[3], 'cx_raw': c[6],
                  'phase': tid.split('-')[0][1:]}
ORDER = list(TASKS)
DEP = {t: expand_task(v['dep_raw']) for t, v in TASKS.items()}
PT = {'S': 0.5, 'M': 1.0, 'L': 2.25, 'XL': 4.0}
UB = {'S': 0.5, 'M': 1.5, 'L': 3.0, 'XL': 4.0}
PHASES = ['0', '1a', '1b', '2', '3', '4']
END = {'0': 'T0-17', '1a': 'T1a-11', '1b': 'T1b-03', '2': 'T2-12', '3': 'T3-10', '4': 'T4-05'}


def cx(t):
    return sb(TASKS[t]['cx_raw']).split('（')[0].strip()


def w(t):
    return PT[cx(t)]


def byphase(ph):
    return [t for t in ORDER if TASKS[t]['phase'] == ph]


def topo(dep):
    indeg = {t: len(dep[t]) for t in dep}
    adj = collections.defaultdict(list)
    for t in dep:
        for p in dep[t]:
            adj[p].append(t)
    q = [t for t in dep if indeg[t] == 0]
    out = []
    while q:
        x = q.pop(0)
        out.append(x)
        for y in adj[x]:
            indeg[y] -= 1
            if indeg[y] == 0:
                q.append(y)
    return out


def longest(dep, weights, nodes):
    tp = topo(dep)
    best, pred = {}, {}
    for t in tp:
        if t not in nodes:
            continue
        bp, bv = None, 0.0
        for p in dep[t]:
            if p in best and best[p] > bv:
                bv, bp = best[p], p
        best[t] = bv + weights(t)
        pred[t] = bp
    return best, pred


def path_of(pred, end):
    out, cur = [], end
    while cur:
        out.append(cur)
        cur = pred[cur]
    return out[::-1]


def changelog_entry(version):
    lines = DC.lines
    st = None
    for i, ln in enumerate(lines):
        if re.match(r'^## \[%s\]' % re.escape(version), ln):
            st = i
            break
    if st is None:
        return None
    en = len(lines)
    for j in range(st + 1, len(lines)):
        if lines[j].startswith('## '):
            en = j
            break
    body = lines[st:en]
    subs, cur = {}, None
    for ln in body:
        m = re.match(r'^### (.+)$', ln)
        if m:
            cur = m.group(1).strip()
            subs[cur] = []
        elif cur is not None:
            subs[cur].append(ln)
    return {k: '\n'.join(v) for k, v in subs.items()}


def prev_commit():
    cur = nver(ver_of(D1.text))
    rc, out, _ = git('log', '--format=%H')
    if rc:
        return None, cur
    for h in out.split():
        rc2, txt, _ = git('show', '%s:docs/%s' % (h, N1))
        if rc2:
            continue
        v = ver_of(txt)
        if v and nver(v) != cur:
            return h, cur
    return None, cur


class C:
    def __init__(self):
        self.fail = []
        self.info = []

    def ck(self, cond, msg):
        if not cond:
            self.fail.append(msg)
        return bool(cond)

    def note(self, msg):
        self.info.append(msg)


CHECKS = []


def check(name):
    def deco(fn):
        CHECKS.append((name, fn))
        return fn
    return deco


def sum_expr(s):
    return sum(int(x) for x in re.findall(r'\d+', s))


# ---------------------------------------------------------------- A 系列

@check('A1')
def a1(c):
    ids = list(FR4)
    c.ck(len(ids) == len(set(ids)), '§4 ID 重复：%s' % [k for k, v in collections.Counter(ids).items() if v > 1])
    stages = {}
    for _h, rs in D1.tables('8.1'):
        for i in rs:
            cc = row(D1.lines[i - 1])
            if len(cc) != 4:
                continue
            k = sb(cc[0])
            if k == '阶段' or set(k) <= set('-: '):
                continue
            stages[k] = expand_fr(cc[2])
    cov = collections.Counter()
    for k, v in stages.items():
        c.note('阶段 %s：%d 条' % (k, len(v)))
        cov.update(v)
    c.ck(set(cov) == set(ids), '§8.1 覆盖差集：§4 独有 %s / §8.1 独有 %s'
         % (sorted(set(ids) - set(cov)), sorted(set(cov) - set(ids))))
    multi = sorted(k for k, v in cov.items() if v > 1)
    c.ck(not multi, '跨阶段重复：%s' % multi)
    c.note('§4 现役 %d 条，§8.1 六阶段并集 %d 条' % (len(ids), len(cov)))


@check('A1 附')
def a1_extra(c):
    lo = hi = 0.0
    rows = []
    for _h, rs in D1.tables('8.1'):
        for i in rs:
            cc = row(D1.lines[i - 1])
            if len(cc) != 4:
                continue
            k, dur = sb(cc[0]), sb(cc[1])
            if k == '阶段' or set(k) <= set('-: '):
                continue
            rows.append((i, k, dur))
            m = re.match(r'^([\d.]+)—([\d.]+) 周', dur)
            if m:
                lo += float(m.group(1))
                hi += float(m.group(2))
            elif '持续' in dur:
                c.note('阶段 %s「持续」不计入合计' % k)
            else:
                c.ck(False, 'L%d 阶段 %s 工期列无法解析：%s' % (i, k, dur))
    total = [ln for ln in D1.sec('8.1') if ln.startswith('**合计')]
    c.ck(len(total) == 1, '§8.1 合计行数 %d != 1' % len(total))
    if total:
        m = re.search(r'合计 ([\d.]+)—([\d.]+) 周', total[0])
        c.ck(m is not None, '合计行无法解析：%s' % total[0])
        if m:
            c.ck(abs(float(m.group(1)) - lo) < 1e-9 and abs(float(m.group(2)) - hi) < 1e-9,
                 '合计声称 %s—%s 周，逐行算术 %.1f—%.1f 周' % (m.group(1), m.group(2), lo, hi))
    c.note('阶段 0—3 工期算术 %.1f—%.1f 周' % (lo, hi))


OPERATORS = {'+': 'Add', '-': 'Sub', '*': 'Mul', '&': 'And', '|': 'Or', '^': 'Xor',
             '~': 'Not', '!': 'LogicNot', '==': 'Eq', '!=': 'Neq', '<': 'Lt',
             '<=': 'Le', '>': 'Gt', '>=': 'Ge', '<<': 'Shl', '>>': 'Shr', '?:': 'Mux'}
DEGRADE = {'and': ['And'], 'or': ['Or'], 'xor': ['Xor'], 'not': ['Not'], 'buf': [],
           'nand': ['Not', 'And'], 'nor': ['Not', 'Or'], 'xnor': ['Not', 'Xor']}


@check('A2')
def a2(c):
    txt = D1.sec_text('4.6.4')
    m = re.search(r'\*\*运算符\*\*：(.+)', txt)
    c.ck(m is not None, '§4.6.4 未找到「运算符」声明行')
    if m:
        toks = m.group(1).replace('`', '').split()
        c.ck(set(toks) == set(OPERATORS), '运算符集合与映射表不符：多 %s 缺 %s'
             % (sorted(set(toks) - set(OPERATORS)), sorted(set(OPERATORS) - set(toks))))
        bad = sorted({OPERATORS[t] for t in toks if t in OPERATORS} - set(NK))
        c.ck(not bad, '运算符降级目标不在 NodeKind：%s' % bad)
        c.note('%d 个运算符全部有 NodeKind 落点' % len(toks))
    for pat, target in [(r'\*\*位选/切片\*\*', 'Slice'), (r'\*\*拼接\*\*', 'Concat'),
                        (r'\*\*常量\*\*', 'Const')]:
        c.ck(re.search(pat, txt) is not None, '§4.6.4 缺 %s 声明' % pat)
        c.ck(target in NK, '%s 不在 NodeKind' % target)
    kinds = set()
    for _h, rs in D1.tables('4.6.4'):
        for i in rs:
            cc = row(D1.lines[i - 1])
            if len(cc) != 3:
                continue
            k = unparen(cc[0].replace('`', ''))
            if k in ('节点',) or set(k) <= set('-: '):
                continue
            kinds.update(split_kinds(k))
    c.ck(kinds <= set(NK), '位宽规则表含未知 NodeKind：%s' % sorted(kinds - set(NK)))
    dg = D1.sec_text('4.6.8')
    for prim, targets in DEGRADE.items():
        c.ck(re.search(r'`%s\s*(?:→|->)' % prim, dg) is not None or prim == 'buf',
             '§4.6.8 缺 `%s` 降级规则' % prim)
        c.ck(set(targets) <= set(NK), '`%s` 降级目标不在 NodeKind：%s' % (prim, targets))
    c.note('位宽规则表 %d kind；门级降级 8 种' % len(kinds))


@check('A3')
def a3(c):
    cover = set()
    for _h, rs in D1.tables('7.5.1'):
        for i in rs:
            cc = row(D1.lines[i - 1])
            if len(cc) != 3:
                continue
            k = sb(cc[0])
            if k == 'NodeKind' or set(k) <= set('-: '):
                continue
            m = re.match(r'^P0 核心运算 (\d+) 种$', k)
            if m:
                c.ck(int(m.group(1)) == len(P0OPS), '§7.5.1 声称 P0 运算 %s 种，§7.9 实为 %d' % (m.group(1), len(P0OPS)))
                cover.update(P0OPS)
                continue
            m = re.match(r'^P1 运算 (\d+) 种$', k)
            if m:
                c.ck(int(m.group(1)) == len(P1OPS), '§7.5.1 声称 P1 运算 %s 种，实为 %d' % (m.group(1), len(P1OPS)))
                cover.update(P1OPS)
                continue
            cover.update(split_kinds(k))
    c.ck(cover == set(NK), '§7.5.1 覆盖差集：缺 %s / 多 %s'
         % (sorted(set(NK) - cover), sorted(cover - set(NK))))
    c.note('§7.5.1 覆盖 %d/%d NodeKind' % (len(cover), len(NK)))


@check('A4a')
def a4a(c):
    cover = set()
    for _h, rs in D1.tables('4.6.10'):
        for i in rs:
            cc = row(D1.lines[i - 1])
            if len(cc) != 2:
                continue
            k = sb(cc[0])
            if k == 'NodeKind' or set(k) <= set('-: '):
                continue
            if k == '导出端口声明顺序':
                continue
            cover.update(split_kinds(k))
    c.ck(cover == set(NK), '§4.6.10 覆盖差集：缺 %s / 多 %s'
         % (sorted(set(NK) - cover), sorted(cover - set(NK))))
    c.ck(len(NK) == 31, '§7.2 NodeKind 计数 %d != 31' % len(NK))
    c.note('§4.6.10 覆盖 %d/%d NodeKind' % (len(cover), len(NK)))


def fixture_tables():
    txt = D1.sec('9.3.1')
    graph, func = [], []
    cur = None
    for ln in txt:
        if ln.startswith('**图等价 fixture'):
            cur = graph
        elif ln.startswith('**功能等价 fixture'):
            cur = func
        elif ln.startswith('**计数校验'):
            cur = None
        elif ln.startswith('|') and cur is not None:
            cc = row(ln)
            if len(cc) != 4:
                continue
            k = sb(cc[0])
            if k == 'NodeKind' or set(k) <= set('-: '):
                continue
            cur.append((k, cc[3]))
    return graph, func


@check('A4b')
def a4b(c):
    c.ck(len(NK) == 31, 'NodeKind %d != 31' % len(NK))
    src = [n for n in NK if n in ('Clock', 'Reset', 'Enable')]
    c.ck(len(src) == 3, '源节点 %d != 3' % len(src))
    expect = len(NK) - 3 - 2
    graph, func = fixture_tables()
    gk = set()
    for k, _n in graph:
        gk.update(split_kinds(k))
    fk = set()
    for k, _n in func:
        fk.update(split_kinds(k))
    c.ck(len(gk) == 25, '图等价 kind 数 %d != 25' % len(gk))
    c.ck(len(fk) == 1, '功能等价 kind 数 %d != 1' % len(fk))
    c.ck(len(gk | fk) == expect, '受测 kind %d != 31−3−2=%d' % (len(gk | fk), expect))
    c.ck(not (gk & set(src)), '受测 kind 含源节点：%s' % sorted(gk & set(src)))
    c.ck(not (gk & {'Bram', 'Dsp'}), '受测 kind 含 Bram/Dsp')
    allow = {expect, len(gk), len(fk)}
    kpat = re.compile(r'(\d+)\s*kind|(\d+)\s*种(?=\s*(?:图等价|Lut))|互逆测试范围\s*(\d+)\s*种')

    def kindnums(txt):
        return {int(g) for m in kpat.finditer(txt) for g in m.groups() if g}

    row6 = FR4.get('FR-CG-06')
    c.ck(row6 is not None, '§4 无 FR-CG-06 行')
    if row6:
        nums = kindnums(' '.join(row6[1]))
        c.ck(expect in nums and nums <= allow,
             'FR-CG-06 行「N kind / N 种」取值 %s，应含 %d 且不超出 %s' % (sorted(nums), expect, sorted(allow)))
    for sec in ('8.1', '8.2'):
        nums = set()
        for ln in D1.sec(sec):
            nums |= kindnums(ln)
        bad = nums - allow
        c.ck(not bad, '§%s 出现「N kind / N 种」取值 %s，超出 %s' % (sec, sorted(bad), sorted(allow)))
        c.ck(expect in nums, '§%s 未出现 %d kind / %d 种' % (sec, expect, expect))
    bullets = [ln for ln in D1.sec('9.3.1') if ln.startswith('- **受测 kind 数**')]
    c.ck(len(bullets) == 1, '§9.3.1 受测 kind 计数式行数 %d != 1' % len(bullets))
    if bullets:
        nums = [int(x) for x in re.findall(r'(?<![\d.])(\d+)(?![\d.])', sb(bullets[0]))]
        c.ck(nums[:6] == [25, 1, 26, 31, 3, 2], '受测 kind 计数式数字序列 %s' % nums[:6])
        c.ck(25 + 1 == 26 == 31 - 3 - 2, '受测 kind 算术不成立')
    c.note('受测 %d kind = 图等价 %d + 功能等价 %d = 31 − 3 − 2' % (expect, len(gk), len(fk)))


@check('A4c')
def a4c(c):
    graph, func = fixture_tables()
    gsum = 0
    for k, n in graph:
        v = int(re.sub(r'[^\d]', '', sb(n)))
        gsum += v
    fsum = sum(int(re.sub(r'[^\d]', '', sb(n))) for _k, n in func)
    distinct = gsum + fsum
    disk = distinct + 1
    c.ck(gsum == 31, '图等价 distinct 小计 %d != 31' % gsum)
    c.ck(fsum == 3, '功能等价份数 %d != 3' % fsum)
    c.ck(distinct == 34, 'distinct 总数 %d != 34' % distinct)
    c.ck(disk == 35, '磁盘份数 %d != 35' % disk)
    txt = D1.sec_text('9.3.1')
    m = re.search(r'图等价 fixture（(\d+) kind / distinct 小计 (\d+) 份）', txt)
    c.ck(m and int(m.group(2)) == gsum, '§9.3.1 图等价标题小计 != 逐行求和 %d' % gsum)
    m = re.search(r'功能等价 fixture（(\d+) kind / (\d+) 份）', txt)
    c.ck(m and int(m.group(2)) == fsum, '§9.3.1 功能等价标题份数 != %d' % fsum)
    for label, pat, want in [
            ('图等价 distinct 小计', r'\*\*图等价 distinct 小计\*\* = ([\d+]+)（[^）]*）= \*\*(\d+)\*\*', gsum),
            ('distinct fixture 总数', r'\*\*distinct fixture 总数\*\* = (\d+) \+ (\d+)（Lut）= \*\*(\d+)\*\*', distinct),
            ('磁盘 fixture 数', r'\*\*磁盘 fixture 数\*\* = (\d+) \+ (\d+)（[^）]*）= \*\*(\d+)\*\*', disk)]:
        mm = re.search(pat, txt)
        c.ck(mm is not None, '§9.3.1 缺「%s」计数式' % label)
        if mm:
            if label == '图等价 distinct 小计':
                c.ck(sum_expr(mm.group(1)) == want, '「%s」加式 %s != %d' % (label, mm.group(1), want))
                c.ck(int(mm.group(2)) == want, '「%s」计数式结果 %s != %d' % (label, mm.group(2), want))
            else:
                gs = [int(x) for x in mm.groups()]
                c.ck(gs[-1] == want, '「%s」计数式结果 %d != %d' % (label, gs[-1], want))
                c.ck(sum(gs[:-1]) == gs[-1], '「%s」加式不成立：%s' % (label, gs))
    for sec in ('8.1', '8.2', '9.5'):
        for ln in D1.sec(sec):
            for mm in re.finditer(r'distinct (?:fixture 总数 = )?(\d+)', ln):
                c.ck(int(mm.group(1)) == distinct, '§%s distinct 引用 %s != %d' % (sec, mm.group(1), distinct))
    a4c_line = [ln for ln in D1.sec('9.5') if '【A4c】' in ln]
    c.ck(len(a4c_line) == 1, '§9.5 A4c 行数 %d != 1' % len(a4c_line))
    if a4c_line:
        nums = [int(x) for x in re.findall(r'= (\d+)', a4c_line[0])]
        c.ck(nums == [distinct, gsum, disk, distinct], '§9.5 A4c 四个数 %s != %s' % (nums, [distinct, gsum, disk, distinct]))
    c.note('distinct %d（图等价 %d + Lut %d）；磁盘 %d' % (distinct, gsum, fsum, disk))


@check('A5a')
def a5a(c):
    body = D1.sec('7.2')
    hit = [i for i, ln in enumerate(body) if re.match(r'^\s*pub name_index\b', ln)]
    c.ck(len(hit) == 1, '§7.2 name_index 定义行 %d != 1' % len(hit))
    if hit:
        prev = body[hit[0] - 1].strip()
        c.ck(prev == '#[serde(skip)]', 'name_index 上一行为 %r，应为 #[serde(skip)]' % prev)
        c.note('§7.2 L%d 上一行 = %s' % (D1.ranges['7.2'][0] + hit[0] - 1, prev))


def old_fr4():
    h, _cur = prev_commit()
    if not h:
        return None, None
    rc, txt, _ = git('show', '%s:docs/%s' % (h, N1))
    if rc:
        return h, None
    d = Doc.__new__(Doc)
    d.name = N1
    d.raw = txt.encode('utf-8')
    d.text = txt.replace('\r\n', '\n')
    d.lines = d.text.split('\n')
    d.fence, d.ranges = set(), {}
    d._scan()
    return h, fr4_rows(d)


@check('A6')
def a6(c):
    h, old = old_fr4()
    c.ck(h is not None, '无法由 git log 回溯解析 prev_commit')
    if not h or old is None:
        return
    c.note('prev_commit = %s' % h[:7])
    rc, diff, _ = git('diff', h, '--', 'docs/' + N1)
    c.ck(rc == 0, 'git diff 失败')
    new = FR4
    changed = set()
    for k in set(old) | set(new):
        if k not in old or k not in new:
            changed.add(k)
            continue
        a = norm(old[k][1][2]) + norm(old[k][1][5])
        b = norm(new[k][1][2]) + norm(new[k][1][5])
        if a != b:
            changed.add(k)
    entry = changelog_entry(ver_of(D1.text))
    c.ck(entry is not None, 'CHANGELOG 无当前版本 %s 条目' % ver_of(D1.text))
    if entry is None:
        return
    declared = set(FRID.findall(entry.get('Changed FR IDs', '')))
    c.ck(changed == declared, 'A6 集合不等：变更集−台账 %s / 台账−变更集 %s'
         % (sorted(changed - declared), sorted(declared - changed)))
    c.note('§4 行 %d → %d；变更集 %s；台账 %s' % (len(old), len(new), sorted(changed), sorted(declared)))


@check('A6 前置')
def a6_pre(c):
    c.ck((DOCS / NC).exists(), 'docs/CHANGELOG.md 不存在')
    s, e = DC.ranges.get('附录 B', (None, None)) if '附录 B' in DC.ranges else (None, None)
    rows = []
    started = False
    for i, ln in enumerate(DC.lines, 1):
        if ln.startswith('## 附录 B'):
            started = True
            continue
        if started and ln.startswith('## '):
            break
        if started and ln.startswith('|'):
            cc = row(ln)
            if len(cc) != 3:
                continue
            v = sb(cc[0])
            if v == '版本' or set(v) <= set('-: '):
                continue
            m = re.search(r'`([0-9a-f]{7,40})`', cc[1])
            rows.append((i, v, m.group(1) if m else None))
    c.ck(len(rows) >= 1, '附录 B 无可校验行')
    for i, v, h in rows:
        if not c.ck(h is not None, 'L%d 版本 %s 无 hash' % (i, v)):
            continue
        rc, _o, _e = git('cat-file', '-e', h + '^{commit}')
        if not c.ck(rc == 0, 'L%d %s hash %s 不可解析' % (i, v, h)):
            continue
        rc2, txt, _ = git('show', '%s:docs/%s' % (h, N1))
        if not c.ck(rc2 == 0, 'L%d %s 下无 %s' % (i, v, N1)):
            continue
        tok = ver_of(txt)
        c.ck(tok is not None and nver(tok) == nver(v),
             'L%d 表版本 %s != commit %s 文档版本头 %s' % (i, v, h, tok))
    h, cur = prev_commit()
    c.ck(h is not None, 'prev_commit 无法由 git log 回溯解析（当前版本 %s）' % cur)
    c.note('附录 B %d 行全部校验；prev_commit=%s' % (len(rows), (h or '')[:7]))


BCODE_DEF = set()
for _h, rs in D1.tables('9.6'):
    for i in rs:
        m = re.match(r'^\|\s*\**\s*(B\d+)\s*\**\s*\|', D1.lines[i - 1])
        if m:
            BCODE_DEF.add(m.group(1))
OQ_DEF = {}
for i, ln in enumerate(D1.sec('10'), D1.ranges['10'][0]):
    m = re.match(r'^\|\s*\**\s*(OQ-(?:\d+|A))\s*\**\s*\|', ln)
    if m:
        cc = row(ln)
        OQ_DEF[m.group(1)] = sb(cc[2]) if len(cc) == 3 else ''
RDEF = set()
for d in (D1, D2):
    for ln in d.lines:
        m = re.match(r'^\|\s*\**\s*(R-\d+)\s*\**\s*\|', ln)
        if m:
            RDEF.add(m.group(1))


def collect_refs(pat, docs):
    out = set()
    for d in docs:
        out.update(re.findall(pat, d.text))
    return out


@check('A7 正向')
def a7_fwd(c):
    bref = collect_refs(r'(?<![A-Za-z0-9])(B\d+)', DOCS3)
    for d in DOCS3:
        for m in re.finditer(r'(?<![A-Za-z0-9])B(\d+)\s*[—\-–]\s*B?(\d+)', d.text):
            a, b = int(m.group(1)), int(m.group(2))
            if b >= a and b - a < 50:
                bref.update('B%d' % k for k in range(a, b + 1))
    c.ck(bref <= BCODE_DEF, 'B 编号悬空：%s' % sorted(bref - BCODE_DEF))
    c.ck(BCODE_DEF == {'B1', 'B2', 'B3', 'B4', 'B5'}, '§9.6 基准定义集 %s' % sorted(BCODE_DEF))
    oref = set()
    for d in DOCS3 + [DC]:
        oref.update(re.findall(r'OQ-(?:\d+|A)', d.text))
    c.ck(oref <= set(OQ_DEF), 'OQ 编号悬空：%s' % sorted(oref - set(OQ_DEF)))
    rref = collect_refs(r'(?<![A-Za-z])(R-\d+)', DOCS3)
    c.ck(rref <= RDEF, 'R 编号悬空：%s' % sorted(rref - RDEF))
    defined = set(DIAGCODES)
    for d in DOCS3:
        defined.update(d.structs())
        for _n, vs in d.enums().items():
            defined.update(vs)
        defined.update(re.findall(r'pub type (\w+)', d.text))
    prose = {'Decisions', 'Fixed', 'Notes', 'Added', 'Changed', 'HEAD', 'None', 'Some',
             'Ok', 'Err', 'Unreleased', 'BREAKING'}
    dpats = [re.compile(r'(?:诊断|报|发|返回)\s*`([A-Z]\w+)`'),
             re.compile(r'`([A-Z]\w+)`\s*(?:Warning|Error|Info|诊断)')]
    unknown = collections.defaultdict(list)
    hits = 0
    for d in DOCS3:
        for i, ln in enumerate(d.lines, 1):
            for p in dpats:
                for m in p.finditer(ln):
                    hits += 1
                    t = m.group(1)
                    if t in defined or t in prose:
                        continue
                    unknown[t].append('%s:L%d' % (d.name, i))
    c.ck(hits > 0, '诊断名位置模式命中 0 次，规则失效')
    c.ck(not unknown, '诊断上下文出现未定义标识符：%s' % dict(unknown))
    c.note('B %d 引用 / OQ %d 引用 / R %d 引用 / DiagCode %d 定义 / 诊断名位置命中 %d'
         % (len(bref), len(oref), len(rref), len(DIAGCODES), hits))


@check('A7 反向')
def a7_rev(c):
    h, old = old_fr4()
    if not h:
        c.ck(False, '无法解析 prev_commit，A7 反向不可判定')
        return
    rc, txt, _ = git('show', '%s:docs/%s' % (h, N1))
    if rc:
        c.ck(False, '无法取 prev_commit 下的 001')
        return
    old_oq = set(re.findall(r'^\|\s*\**\s*(OQ-(?:\d+|A))\s*\**\s*\|', txt, re.M))
    new = set(OQ_DEF) - old_oq
    entry = changelog_entry(ver_of(D1.text))
    c.ck(entry is not None, 'CHANGELOG 无当前版本条目')
    dec = set(re.findall(r'OQ-(?:\d+|A)', (entry or {}).get('Decisions', '')))
    closed = {k for k in new if OQ_DEF.get(k, '').startswith('已关闭')}
    c.ck(closed <= dec, '本轮新增已关闭 OQ 未在 Decisions 落地：%s' % sorted(closed - dec))
    for k in sorted(new):
        c.ck(k in OQ_DEF, '新增 OQ %s 无 §10 定义行' % k)
    c.note('prev=%s 新增 OQ %s（已关闭 %s），Decisions 含 %s'
         % (h[:7], sorted(new), sorted(closed), sorted(dec & new)))


REQUIRED_ENUMS = ['PortKind', 'Direction', 'Edge', 'ResetKind', 'ResizeMode',
                  'EventKind', 'Severity', 'DiagCode']
STIMULUS_KEYS = ['period_cycles', 'active_low', 'primary', 'running',
                 'ClockStimulus', 'ResetStimulus', 'EnableStimulus', 'StimulusConfig']


@check('A8')
def a8(c):
    en = D1.enums()
    s78 = D1.sec_text('7.8')
    for name in REQUIRED_ENUMS:
        c.ck(name in en and ('pub enum %s' % name) in s78, '§7.8 缺枚举 %s' % name)
    c.ck(en.get('Direction') == ['In', 'Out'], 'Direction 变体 %s' % en.get('Direction'))
    c.ck(en.get('PortKind') == ['Data', 'Clock', 'Reset', 'Enable'], 'PortKind 变体 %s' % en.get('PortKind'))
    pp = re.search(r'pub enum PrimitiveParams \{(.*?)\n\}', D1.sec_text('7.2'), re.S)
    c.ck(pp is not None, '§7.2 缺 PrimitiveParams')
    if pp:
        body = pp.group(1)
        leak = [k for k in STIMULUS_KEYS if re.search(r'\b%s\b' % k, body)]
        c.ck(not leak, 'PrimitiveParams 含激励参数：%s' % leak)
    sc = re.search(r'pub struct StimulusConfig \{(.*?)\n\}', D1.sec_text('7.2'), re.S)
    c.ck(sc is not None, '§7.2 缺 StimulusConfig')
    if sc:
        for f in ('clock', 'reset', 'enable', 'inputs'):
            c.ck(re.search(r'pub %s\s*:' % f, sc.group(1)) is not None, 'StimulusConfig 缺字段 %s' % f)
        c.ck('InstancePath' in sc.group(1), 'StimulusConfig 键不是 InstancePath')
    for d in DOCS3 + [DC]:
        for lang, a, b, body in d.code_blocks():
            for k, ln in enumerate(body):
                c.ck('**' not in ln, '%s L%d 代码块内 Markdown 粗体泄漏：%s' % (d.name, a + k + 1, ln.strip()[:60]))
    bad = []
    for d in DOCS3 + [DC]:
        for h, rs in d.tables():
            n = len(cells(d.lines[h - 1]))
            for i in rs:
                if len(cells(d.lines[i - 1])) != n:
                    bad.append('%s:L%d(%d!=%d)' % (d.name, i, len(cells(d.lines[i - 1])), n))
    c.ck(not bad, '表行分列数与表头不符：%s' % bad[:12])
    c.note('枚举 %d 个；代码块 %d 个；表块 %d 个'
         % (len(REQUIRED_ENUMS), sum(len(d.code_blocks()) for d in DOCS3), sum(len(d.tables()) for d in DOCS3)))


@check('A9a')
def a9a(c):
    for d in DOCS3:
        names = d.structs()
        dup = sorted(k for k, v in collections.Counter(names).items() if v > 1)
        c.ck(not dup, '%s 重复定义：%s' % (d.name, dup))
        c.note('%s 定义 %d 个，重复 0' % (d.name, len(names)))


@check('A10')
def a10(c):
    n = len(P0ROWS)
    c.ck(n == 20, '§7.9 清单长度 %d != 20' % n)
    c.ck([i for i, _n, _c in P0ROWS] == list(range(1, n + 1)), '§7.9 序号不连续')
    c.ck(len(set(P0NAMES)) == n, '§7.9 清单有重复 NodeKind')
    c.ck(set(P0NAMES) <= set(NK), '§7.9 含未知 NodeKind：%s' % sorted(set(P0NAMES) - set(NK)))
    c.ck(len(NK) - len(P1OPS) - 2 == n, '31 − P1 %d − 2 != %d' % (len(P1OPS), n))
    cats = collections.Counter(cat for _i, _n, cat in P0ROWS)
    c.ck(cats['基础'] == 5 and cats['源'] == 3 and cats['P0 运算'] == 11 and cats['层次'] == 1,
         '§7.9 类别分布 %s' % dict(cats))
    rules = [
        (r'(?:P0 )?核心 (\d+) 种(?!运算)', n),
        (r'(\d+) 种 P0 核心(?!运算)', n),
        (r'P0 核心运算 (\d+) 种', len(P0OPS)),
        (r'P0 核心 (\d+) 种运算', len(P0OPS)),
        (r'(\d+) 种 P0 核心运算', len(P0OPS)),
        (r'P0 运算 (\d+) 种', len(P0OPS)),
        (r'(\d+) 种 P0 运算', len(P0OPS)),
        (r'P1 运算 (\d+) 种', len(P1OPS)),
        (r'(\d+) 种 P1 运算', len(P1OPS)),
    ]
    hitc = collections.Counter()
    for d in DOCS3:
        for i, ln in enumerate(d.lines, 1):
            for ri, (pat, want) in enumerate(rules):
                for m in re.finditer(pat, ln):
                    hitc[ri] += 1
                    c.ck(int(m.group(1)) == want,
                         '%s:L%d「%s」应为 %d' % (d.name, i, m.group(0), want))
    c.ck(hitc[0] > 0, '「核心 N 种」规则命中 0 次，规则失效')
    eq = [ln for ln in D1.sec('7.9') if ln.startswith('**等价关系**')]
    c.ck(len(eq) == 1, '§7.9 等价关系行数 %d != 1' % len(eq))
    if eq:
        nums = [int(x) for x in re.findall(r'(\d+)', re.sub(r'P[012]', '', eq[0]))]
        c.ck(nums[:8] == [20, 5, 3, 11, 1, 31, 9, 2], '等价关系数字序列 %s' % nums[:8])
        c.ck(5 + 3 + 11 + 1 == 20 == 31 - 9 - 2, '等价关系算术不成立')
    c.note('§7.9 = 20 = 基础 5 + 源 3 + P0 运算 11 + 层次 1 = 31 − 9 − 2；计数式命中 %s'
         % dict(hitc))


@check('验收列只增不减')
def acc_only_grow(c):
    h, old = old_fr4()
    if not h or old is None:
        c.ck(False, '无法解析 prev_commit，验收列比较不可判定')
        return
    entry = changelog_entry(ver_of(D1.text)) or {}
    removed_txt = norm(entry.get('Removed Acceptance Elements', ''))
    missing = []
    for k in sorted(set(old) & set(FR4)):
        o = {norm(x) for x in re.split(r'[；;]', old[k][1][5]) if norm(x)}
        n = {norm(x) for x in re.split(r'[；;]', FR4[k][1][5]) if norm(x)}
        for el in sorted(o - n):
            if el not in removed_txt:
                missing.append((k, el[:60]))
    c.ck(not missing, '验收要素被删除且未登记：%s' % missing)
    c.note('比较 %d 行验收列；Removed Acceptance Elements = %s'
         % (len(set(old) & set(FR4)), sb(entry.get('Removed Acceptance Elements', '')).split('\n')[0][:60]))


# ---------------------------------------------------------------- K 系列

@check('K1')
def k1(c):
    bad = []
    for i, ln in enumerate(D3.lines, 1):
        if not ln.startswith('| **T'):
            continue
        cc = cells(ln)
        tid = sb(cc[1]) if len(cc) > 1 else ''
        if TASKID.match(tid) and len(cc) != 8:
            bad.append((i, tid, len(cc)))
    c.ck(not bad, '任务表非 6 列：%s' % bad)
    c.ck(len(ORDER) == len(set(ORDER)), '任务 ID 重复')
    badcx = [(t, cx(t)) for t in ORDER if cx(t) not in PT]
    c.ck(not badcx, '复杂度非法：%s' % badcx)
    dang = [(t, p) for t in ORDER for p in DEP[t] if p not in TASKS]
    c.ck(not dang, '依赖列悬空 ID：%s' % dang)
    tp = topo(DEP)
    c.ck(len(tp) == len(ORDER), '依赖图有环：拓扑 %d/%d' % (len(tp), len(ORDER)))
    edges = {(p, t) for t in ORDER for p in DEP[t]}
    c.ck(len(edges) == sum(len(v) for v in DEP.values()), '依赖边有重复')
    c.note('任务 %d / 依赖边 %d / 拓扑 %d-%d / 环 0' % (len(ORDER), len(edges), len(tp), len(ORDER)))
    summ = summary_line()
    m = re.search(r'\*\*K1\*\* 任务 \*\*(\d+)\*\* / 非 6 列 \*\*(\d+)\*\* / 悬空 ID \*\*(\d+)\*\* / 依赖边 \*\*(\d+)\*\*', summ)
    c.ck(m and tuple(map(int, m.groups())) == (len(ORDER), 0, 0, len(edges)), '总结 K1 数字与实测不符')


def summary_line():
    ls = [ln for ln in D3.lines if ln.startswith('**一句话总结**')]
    return ls[-1] if ls else ''


@check('K2')
def k2(c):
    rows = {}
    for _h, rs in D3.tables('4.1'):
        for i in rs:
            cc = cells(D3.lines[i - 1])
            if len(cc) != 11:
                continue
            k = sb(cc[1])
            if k == '阶段' or set(k) <= set('-: '):
                continue
            rows[k] = (i, cc)
    agg = collections.Counter()
    agn, agw = 0, 0.0
    for k in ['0', '1a', '1b', '2', '3', '4', 'TX']:
        c.ck(k in rows, '§4.1 缺阶段行 %s' % k)
        if k not in rows:
            continue
        i, cc = rows[k]
        ph = 'X' if k == 'TX' else k
        ts = byphase(ph)
        cnt = collections.Counter(cx(t) for t in ts)
        s = sum(w(t) for t in ts)
        exp = [str(len(ts)), str(cnt['S']), str(cnt['M']), str(cnt['L']), str(cnt['XL'])]
        got = [sb(x) for x in cc[2:7]]
        c.ck(exp == got, 'L%d 阶段 %s n/S/M/L/XL 声称 %s 实算 %s' % (i, k, got, exp))
        gw = float(re.sub(r'[^\d.]', '', sb(cc[7])))
        c.ck(abs(gw - s) < 1e-9, 'L%d 阶段 %s 工时声称 %.2f 实算 %.2f' % (i, k, gw, s))
        if ph in PHASES[:5]:
            agn += len(ts)
            agw += s
            agg.update(cnt)
    allts = ORDER
    cntall = collections.Counter(cx(t) for t in allts)
    for label, n, cnt, s in [('合计（阶段 0—3）', agn, agg, agw),
                             ('合计（含阶段 4 + TX）', len(allts), cntall, sum(w(t) for t in allts))]:
        c.ck(label in rows, '§4.1 缺合计行 %s' % label)
        if label not in rows:
            continue
        i, cc = rows[label]
        exp = [str(n), str(cnt['S']), str(cnt['M']), str(cnt['L']), str(cnt['XL'])]
        got = [sb(x) for x in cc[2:7]]
        c.ck(exp == got, 'L%d %s 声称 %s 实算 %s' % (i, label, got, exp))
        gw = float(re.sub(r'[^\d.]', '', sb(cc[7])))
        c.ck(abs(gw - s) < 1e-9, 'L%d %s 工时声称 %.2f 实算 %.2f' % (i, label, gw, s))
    sub = {}
    for name in ['0a', '0b', '1a-core', '1a-gui']:
        pat = r'\*\*' + re.escape(name) + r'（(?:[^：（]*：)?([^，]+)，(\d+) 个任务，([^，]+)，([\d.]+) 天）\*\*'
        hits = [(i, m) for i, ln in enumerate(D3.lines, 1) for m in [re.search(pat, ln)] if m]
        c.ck(len(hits) == 1, '§17.2 子阶段 %s 声明行 %d != 1' % (name, len(hits)))
        if not hits:
            continue
        i, m = hits[0]
        ts = [t for t in expand_task(m.group(1)) if t in TASKS]
        cnt = collections.Counter(cx(t) for t in ts)
        real = sum(w(t) for t in ts)
        decl = {}
        for tok in m.group(3).split('/'):
            mm = re.match(r'^(S|M|L|XL)(\d+)$', tok.strip())
            if mm:
                decl[mm.group(1)] = int(mm.group(2))
        exp = {k: v for k, v in cnt.items() if v}
        c.ck(len(ts) == int(m.group(2)) and decl == exp and abs(float(m.group(4)) - real) < 1e-9,
             'L%d %s n=%s/%d 复杂度%s/%s 工时%s/%.2f' % (i, name, m.group(2), len(ts), decl, exp, m.group(4), real))
        sub[name] = (len(ts), real)
    if len(sub) == 4:
        c.ck(sub['0a'][0] + sub['0b'][0] == len(byphase('0'))
             and abs(sub['0a'][1] + sub['0b'][1] - sum(w(t) for t in byphase('0'))) < 1e-9,
             '0a+0b != 阶段 0')
        c.ck(sub['1a-core'][0] + sub['1a-gui'][0] == len(byphase('1a'))
             and abs(sub['1a-core'][1] + sub['1a-gui'][1] - sum(w(t) for t in byphase('1a'))) < 1e-9,
             '1a-core+1a-gui != 阶段 1a')
    c.note('阶段 0—3：%d 任务 S%d M%d L%d XL%d = %.2f 天；全部：%d 任务 = %.2f 天'
         % (agn, agg['S'], agg['M'], agg['L'], agg['XL'], agw, len(allts), sum(w(t) for t in allts)))


def intervals():
    out = {}
    for _h, rs in D3.tables('2.2'):
        for i in rs:
            cc = row(D3.lines[i - 1])
            if len(cc) != 4:
                continue
            k = sb(cc[0])
            if k not in PT:
                continue
            txt = sb(cc[2])
            m = re.match(r'^≤\s*([\d.]+) 天', txt)
            if m:
                iv = (0.0, float(m.group(1)))
            else:
                m = re.match(r'^([\d.]+)—([\d.]+) 天', txt)
                if m:
                    iv = (float(m.group(1)), float(m.group(2)))
                else:
                    m = re.match(r'^>\s*([\d.]+) 天', txt)
                    iv = (float(m.group(1)), None) if m else None
            pt = float(re.sub(r'[^\d.]', '', sb(cc[3])))
            out[k] = (iv, pt)
    return out


@check('K3')
def k3(c):
    iv = intervals()
    c.ck(set(iv) == set(PT), '§2.2 复杂度行缺失：%s' % sorted(set(PT) - set(iv)))
    for k, (rng, pt) in iv.items():
        c.ck(abs(pt - PT[k]) < 1e-9, '%s 点估算 %.2f != 脚本口径 %.2f' % (k, pt, PT[k]))
        if rng:
            lo, hi = rng
            c.ck(lo <= pt and (hi is None or pt <= hi), '%s 点估算 %.2f 不在区间 %s' % (k, pt, rng))
    prom = {}
    for _h, rs in D3.tables('4.1'):
        for i in rs:
            cc = cells(D3.lines[i - 1])
            if len(cc) != 11:
                continue
            k = sb(cc[1])
            if k not in PHASES[:5]:
                continue
            m = re.search(r'（([\d.]+)—([\d.]+) 天）', sb(cc[8]))
            c.ck(m is not None, 'L%d 阶段 %s 承诺列无「天」区间' % (i, k))
            if m:
                prom[k] = (i, float(m.group(1)), float(m.group(2)), sb(cc[9]))
    for k, (i, lo, hi, verdict) in prom.items():
        s = sum(w(t) for t in byphase(k))
        got = verdict.replace(' ', '').replace('*', '')
        if lo <= s <= hi:
            ok, want = got == '在范围内', '在范围内'
        else:
            kind = '超出上限' if s > hi else '低于下限'
            delta = s - hi if s > hi else lo - s
            m = re.match(r'^(超出上限|低于下限)([\d.]+)天$', got)
            ok = bool(m) and m.group(1) == kind and abs(float(m.group(2)) - delta) < 1e-9
            want = '%s %g 天' % (kind, delta)
        c.ck(ok, 'L%d 阶段 %s 估算 %.2f 承诺[%.1f,%.1f] 应判「%s」，文档写「%s」'
             % (i, k, s, lo, hi, want, verdict))
    tot = [(i, cells(ln)) for i, ln in enumerate(D3.lines, 1)
           if len(cells(ln)) == 11 and sb(cells(ln)[1]).startswith('合计（阶段 0—3）')]
    c.ck(len(tot) == 1, '合计（阶段 0—3）行数 %d != 1' % len(tot))
    if tot:
        i, cc = tot[0]
        s03 = sum(w(t) for t in ORDER if TASKS[t]['phase'] in PHASES[:5])
        m = re.search(r'（([\d.]+)—([\d.]+) 天）', sb(cc[8]))
        c.ck(m is not None, '合计行承诺列无「天」区间')
        if m:
            lo, hi = float(m.group(1)), float(m.group(2))
            xl = sum(PT['XL'] for t in ORDER if TASKS[t]['phase'] in PHASES[:5] and cx(t) == 'XL')
            after = s03 - xl
            txt = sb(cc[9])
            c.ck(lo <= s03 <= hi and '名义在区间内' in txt, '合计行名义判定与区间不符')
            for needle in ['余量仅 %.2f 天' % (s03 - lo), 'XL 占位 %.1f 天' % xl,
                           '扣除后 %.2f 天' % after, '低于下限 %.2f 天' % (lo - after)]:
                c.ck(needle in txt, 'L%d 合计行缺限定数「%s」' % (i, needle))
        ub = sum(UB[cx(t)] for t in ORDER if TASKS[t]['phase'] in PHASES[:5])
        note = [ln for ln in D3.sec('2.2') if '全部取上界' in ln]
        c.ck(len(note) == 1, '§2.2「全部取上界」注行数 %d != 1' % len(note))
        if note:
            c.ck('%.1f 天' % ub in note[0], '§2.2 上界口径声称 != 实算 %.1f 天' % ub)
        c.note('阶段 0—3 名义 %.2f 天；全部取上界 %.1f 天' % (s03, ub))


SMAP = {'5.2': '0', '6.2': '1a', '7.2': '1b', '8.2': '2', '9.2': '3', '10.2': '4'}


def mermaid_graphs():
    out = []
    cur = None
    for i, ln in enumerate(D3.lines, 1):
        s = ln.strip()
        if s == '```mermaid':
            cur = [i, []]
        elif cur is not None and s == '```':
            out.append((cur[0], i, cur[1]))
            cur = None
        elif cur is not None:
            cur[1].append(ln)
    res = []
    for a, b, body in out:
        sec = None
        for j in range(a - 1, 0, -1):
            m = re.match(r'^### (\d+\.\d+)', D3.lines[j - 1])
            if m:
                sec = m.group(1)
                break
        edges = set()
        for ln in body:
            s = ln.strip()
            if not s or s.startswith('flowchart') or s.startswith('%%'):
                continue
            parts = [p.strip().split('[')[0].strip() for p in s.split('-->')]
            for x, y in zip(parts, parts[1:]):
                if TASKID.match(x) and TASKID.match(y):
                    edges.add((x, y))
        note = None
        for j in range(b + 1, min(len(D3.lines), b + 4)):
            m = re.search(r'（(\d+) 条边）', D3.lines[j - 1])
            if m:
                note = (j, int(m.group(1)))
                break
        res.append({'sec': sec, 'phase': SMAP.get(sec), 'edges': edges, 'note': note, 'start': a, 'end': b})
    return res


GRAPHS = mermaid_graphs()


@check('K4')
def k4(c):
    c.ck(len(GRAPHS) == 6, 'mermaid 图数 %d != 6' % len(GRAPHS))
    union = set()
    tot = {}
    for g in GRAPHS:
        ph = g['phase']
        c.ck(ph is not None, '§%s 无法映射到阶段' % g['sec'])
        if ph is None:
            continue
        exp = {(p, t) for t in byphase(ph) for p in DEP[t]}
        c.ck(g['edges'] == exp, '§%s 阶段 %s 图边不等：多 %s 缺 %s'
             % (g['sec'], ph, sorted(g['edges'] - exp), sorted(exp - g['edges'])))
        c.ck(g['note'] is not None and g['note'][1] == len(g['edges']),
             '§%s 图注边数 %s != %d' % (g['sec'], g['note'], len(g['edges'])))
        inner = {(p, t) for p, t in g['edges'] if TASKS[p]['phase'] == ph}
        tot[ph] = (len(g['edges']), len(inner), len(g['edges']) - len(inner), g['sec'])
        union |= g['edges']
    pat = r'\*\*阶段 (\S+?)\*\*：见本文 §(\d+\.\d+)（(\d+) 任务，\*\*(\d+) 条边 = 内部 (\d+) \+ 跨阶段输入 (\d+)\*\*'
    hits = [(i, m) for i, ln in enumerate(D3.lines, 1) for m in [re.search(pat, ln)] if m]
    c.ck(len(hits) == 6, '§12 六行汇总命中 %d != 6' % len(hits))
    for i, m in hits:
        ph, sec, n, T, N, M = m.group(1), m.group(2), int(m.group(3)), int(m.group(4)), int(m.group(5)), int(m.group(6))
        c.ck(ph in tot, '§12 L%d 未知阶段 %s' % (i, ph))
        if ph not in tot:
            continue
        real = tot[ph]
        c.ck(sec == real[3] and n == len(byphase(ph)) and T == real[0] and N == real[1] and M == real[2] and N + M == T,
             'L%d 阶段 %s §%s n=%d/%d 总%d/%d 内部%d/%d 跨%d/%d'
             % (i, ph, sec, n, len(byphase(ph)), T, real[0], N, real[1], M, real[2]))
    sN = sum(v[1] for v in tot.values())
    sM = sum(v[2] for v in tot.values())
    sT = sum(v[0] for v in tot.values())
    c.ck(len(union) == sT, '六图并集 %d != 逐图总和 %d（图间有重边）' % (len(union), sT))
    alledges = {(p, t) for t in ORDER for p in DEP[t]}
    diff = alledges - union
    txin = {(p, t) for t in byphase('X') for p in DEP[t]}
    c.ck(diff == txin, '依赖列−六图并集 %s != TX 输入边 %s' % (sorted(diff), sorted(txin)))
    summ = [ln for ln in D3.sec('12') if '六图合计' in ln]
    c.ck(len(summ) == 1, '§12 六图合计句行数 %d != 1' % len(summ))
    if summ:
        c.ck('%d 条边 = 内部 %d + 跨阶段输入 %d' % (sT, sN, sM) in summ[0]
             and '%d 条' % len(alledges) in summ[0], '§12 汇总句数字与实测不符')
    cross = {}
    for _h, rs in D3.tables('12'):
        for i in rs:
            cc = row(D3.lines[i - 1])
            if len(cc) != 2:
                continue
            k = sb(cc[0])
            if k == '阶段' or set(k) <= set('-: '):
                continue
            cross[k] = (i, set(expand_task(cc[1])))
    c.ck(len(cross) == 6, '§12 跨阶段输入边汇总表 %d 行 != 6' % len(cross))
    for k, (i, claim) in cross.items():
        ph = 'X' if k == 'TX' else k
        real = {p for t in byphase(ph) for p in DEP[t] if TASKS[p]['phase'] != ph}
        c.ck(claim == real, 'L%d 阶段 %s 输入源差集：多 %s 缺 %s' % (i, k, sorted(claim - real), sorted(real - claim)))
    c.note('六图 %s；并集 %d = 内部 %d + 跨 %d；依赖列 %d'
         % ('/'.join(str(tot[p][0]) for p in PHASES), sT, sN, sM, len(alledges)))


def gates():
    out = {}
    for ln in D3.sec('12'):
        m = re.match(r'^- 阶段 (\S+) 的\*\*全部\*\*任务，须等 (T[\w-]+)', ln)
        if m:
            out[m.group(1)] = m.group(2)
    return out


GATE = gates()


@check('K5')
def k5(c):
    c.ck(len(GATE) == 5, '§12 阶段门行 %d != 5' % len(GATE))
    for k, v in GATE.items():
        idx = PHASES.index(k) if k in PHASES else -1
        c.ck(idx > 0 and v == END[PHASES[idx - 1]], '阶段门 %s → %s 与阶段验收任务不符' % (k, v))
    core = {t for t in ORDER if TASKS[t]['phase'] != 'X'}
    b0, p0 = longest(DEP, w, core)
    e0 = max(core, key=lambda t: b0[t])
    ties0 = sorted(t for t in core if abs(b0[t] - b0[e0]) < 1e-9)
    c.ck(len(ties0) == 1, '依赖列最长路不唯一：%s' % ties0)
    path0 = path_of(p0, e0)
    gated = {t: list(DEP[t]) for t in ORDER}
    for ph, g in GATE.items():
        for t in byphase(ph):
            if g not in gated[t]:
                gated[t].append(g)
    b1, p1 = longest(gated, w, core)
    e1 = max(core, key=lambda t: b1[t])
    ties1 = sorted(t for t in core if abs(b1[t] - b1[e1]) < 1e-9)
    c.ck(len(ties1) == 1, '门口径最长路不唯一：%s' % ties1)
    path1 = path_of(p1, e1)
    blocks = []
    cur = None
    for i, ln in enumerate(D3.lines, 1):
        s = ln.strip()
        if s.startswith('```'):
            if cur is None:
                cur = []
            else:
                blocks.append(' '.join(cur))
                cur = None
        elif cur is not None:
            cur.append(s)
    paths = [[x.strip() for x in txt.split('→')] for txt in blocks if '→' in txt and 'T0-01' in txt]
    c.ck(len(paths) == 2, '§13 路径代码块 %d != 2' % len(paths))
    for lbl, got, calc, dep in [('依赖列', paths[0] if paths else [], path0, DEP),
                                ('门口径', paths[1] if len(paths) > 1 else [], path1, gated)]:
        c.ck(got == calc, '%s路径与实算不符：文档 %d 节点 / 实算 %d 节点' % (lbl, len(got), len(calc)))
        bad = [(a, b) for a, b in zip(got, got[1:]) if a not in dep.get(b, [])]
        c.ck(not bad, '%s路径含非法边：%s' % (lbl, bad))
    hdr = [ln for ln in D3.sec('13') if '依赖列最长路' in ln and '节点' in ln]
    if hdr:
        m = re.search(r'（(\d+) 节点，([\d.]+) 天）', hdr[0])
        c.ck(m and int(m.group(1)) == len(path0) and abs(float(m.group(2)) - b0[e0]) < 1e-9,
             '§13 无门标题数字 != %d 节点 / %.2f 天' % (len(path0), b0[e0]))
    hdr1 = [ln for ln in D3.sec('13') if '叠加阶段门后' in ln]
    if hdr1:
        m = re.search(r'\*\*(\d+) 节点 / ([\d.]+) 天 / ([\d.]+) 周\*\*', hdr1[0])
        c.ck(m and int(m.group(1)) == len(path1) and abs(float(m.group(2)) - b1[e1]) < 1e-9
             and abs(float(m.group(3)) - b1[e1] / 5) < 1e-9,
             '§13 门口径标题数字 != %d 节点 / %.2f 天 / %.2f 周' % (len(path1), b1[e1], b1[e1] / 5))
    ms = []
    for _h, rs in D3.tables('13'):
        for i in rs:
            cc = row(D3.lines[i - 1])
            if len(cc) != 4 or not re.match(r'^M\d', sb(cc[0])):
                continue
            ms.append((i, sb(cc[0]), sb(cc[1]), float(sb(cc[2])), float(sb(cc[3]))))
    c.ck(len(ms) == 6, '§13 里程碑表 %d 行 != 6' % len(ms))
    for i, m, tid, day, wk in ms:
        c.ck(tid in b1, '里程碑 %s 任务 %s 不在门口径图' % (m, tid))
        if tid in b1:
            c.ck(abs(day - b1[tid]) < 1e-9 and abs(wk - b1[tid] / 5) < 1e-9,
                 'L%d %s %s 表 %.2f/%.2f 实算 %.2f/%.2f' % (i, m, tid, day, wk, b1[tid], b1[tid] / 5))
    c.note('无门 %d 节点 %.2f 天；有门 %d 节点 %.2f 天 %.2f 周' % (len(path0), b0[e0], len(path1), b1[e1], b1[e1] / 5))
    summ = summary_line()
    for lbl, pat, nodes, days in [
            ('无门', r'无门 \*\*(\d+) 节点 / ([\d.]+) 天 / ([\d.]+) 周\*\*', len(path0), b0[e0]),
            ('门口径', r'叠加阶段门 \*\*(\d+) 节点 / ([\d.]+) 天 / ([\d.]+) 周\*\*', len(path1), b1[e1])]:
        m = re.search(pat, summ)
        c.ck(m is not None, '总结缺「%s」路径数字' % lbl)
        if m:
            c.ck(int(m.group(1)) == nodes and abs(float(m.group(2)) - days) < 1e-9
                 and abs(float(m.group(3)) - days / 5) < 1e-9,
                 '总结%s路径数字 %s != %d 节点 / %.2f 天 / %.2f 周'
                 % (lbl, m.groups(), nodes, days, days / 5))


@check('K6')
def k6(c):
    A = B = None
    la = lb = 0
    for i, ln in enumerate(D3.lines, 1):
        if ln.startswith('| **A（'):
            A, la = expand_task(cells(ln)[2]), i
        if ln.startswith('| **B（'):
            B, lb = expand_task(cells(ln)[2]), i
    c.ck(A is not None and B is not None, '§15.2 缺 A/B 分配行')
    if A is None or B is None:
        return
    sa, sb_ = set(A), set(B)
    c.ck(len(A) == len(sa) and len(B) == len(sb_), 'A/B 分配内部有重复 ID')
    c.ck(not (sa & sb_), 'A/B 交集非空：%s' % sorted(sa & sb_))
    c.ck(sa | sb_ == set(ORDER), 'A/B 并集 != 全部任务：缺 %s 多 %s'
         % (sorted(set(ORDER) - (sa | sb_)), sorted((sa | sb_) - set(ORDER))))
    a2b = [(p, t) for t in A for p in DEP[t] if p in sb_]
    c.ck(not a2b, 'A 依赖 B 的边：%s' % a2b)
    line = [ln for ln in D3.sec('15.2') if '分配核验' in ln]
    c.ck(len(line) == 1, '§15.2 分配核验行 %d != 1' % len(line))
    if line:
        m = re.search(r'A=(\d+) / B=(\d+) / 合计 (\d+)', line[0])
        c.ck(m and tuple(map(int, m.groups())) == (len(A), len(B), len(ORDER)),
             '核验行数字 != A=%d B=%d 合计 %d' % (len(A), len(B), len(ORDER)))
    c.ck(D3.raw.endswith(b'\n'), '003 文件末尾无换行符')
    c.note('A=%d B=%d 合计 %d；A→B 边 0；末尾换行符 True' % (len(A), len(B), len(ORDER)))


REF = re.compile(r'(需求文档|需求|设计文档|设计|本文件|本文)?\s*§\s*(\d+(?:\.\d+)*)')
GAP = re.compile(r'^[\s\*/／]+$')
TARGET = {'需求文档': N1, '需求': N1, '设计文档': N2, '设计': N2, '本文件': N3, '本文': N3}


def head_set(d):
    out = set()
    for ln in d.lines:
        m = re.match(r'^#{1,6}\s+(\d+(?:\.\d+)*)[\.\s、]', ln)
        if m:
            out.add(m.group(1))
    return out


HEADS = {N1: head_set(D1), N2: head_set(D2), N3: head_set(D3)}


@check('K7')
def k7(c):
    cnt = collections.Counter()
    bad = []
    total = 0
    for i, ln in enumerate(D3.lines, 1):
        prev, prevend = None, None
        for m in REF.finditer(ln):
            pre, sec = m.group(1), m.group(2)
            if pre:
                tgt = TARGET[pre]
            elif prev is not None and GAP.match(ln[prevend:m.start()]):
                tgt = prev
            else:
                tgt = N2
            total += 1
            cnt[tgt] += 1
            if sec not in HEADS[tgt]:
                bad.append((i, tgt, sec))
            prev, prevend = tgt, m.end()
    c.ck(not bad, '节号引用悬空/错指：%s' % bad[:12])
    c.note('节号引用 %d 处（001 %d / 002 %d / 003 %d），悬空 0'
         % (total, cnt[N1], cnt[N2], cnt[N3]))
    summ = summary_line()
    m = re.search(r'全文 \*\*(\d+)\*\* 处节号引用（001 \*\*(\d+)\*\* / 002 \*\*(\d+)\*\* / 003 \*\*(\d+)\*\*）', summ)
    c.ck(m and tuple(map(int, m.groups())) == (total, cnt[N1], cnt[N2], cnt[N3]),
         '总结 K7 计数 != 实测 %d/%d/%d/%d' % (total, cnt[N1], cnt[N2], cnt[N3]))


# ---------------------------------------------------------------- 额外项（不计入 23 条）

@check('A5b')
def a5b(c):
    crate = ROOT / 'verilite-core'
    src = crate / 'src'
    if not crate.exists():
        c.note('SKIP：verilite-core crate 不存在')
        return 'SKIP'
    rel_src = src.relative_to(ROOT)
    if not src.is_dir():
        c.ck(False, 'source directory %s is missing or not a directory' % rel_src)
        c.note('扫描 0 个 .rs 文件，读取失败 0，GUI 引用 0')
        return
    gui = re.compile(r'\b(egui|eframe|egui_snarl|egui_plot|wgpu|winit)\b')
    try:
        files = sorted(src.rglob('*.rs'))
    except OSError as e:
        c.ck(False, 'source directory %s cannot be scanned: %s'
             % (rel_src, e.strerror or e))
        c.note('扫描 0 个 .rs 文件，读取失败 0，GUI 引用 0')
        return
    hits = []
    read_failures = 0
    for p in files:
        rel = p.relative_to(ROOT)
        try:
            lines = p.read_text(encoding='utf-8').split('\n')
        except UnicodeDecodeError as e:
            read_failures += 1
            c.ck(False, 'source %s is not valid UTF-8 at byte %d (%s)'
                 % (rel, e.start, e.reason))
            continue
        except OSError as e:
            read_failures += 1
            c.ck(False, 'source %s cannot be read: %s' % (rel, e.strerror or e))
            continue
        for i, ln in enumerate(lines, 1):
            if gui.search(ln):
                hits.append('%s:%d' % (rel, i))
    c.ck(not hits, 'verilite-core 含 GUI 类型引用：%s' % hits)
    c.note('扫描 %d 个 .rs 文件，读取失败 %d，GUI 引用 %d'
           % (len(files), read_failures, len(hits)))


def lossy_output():
    for stream in (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, 'reconfigure', None)
        if reconfigure is not None:
            try:
                reconfigure(errors='replace')
            except (OSError, ValueError):
                pass


def main():
    lossy_output()
    verbose = '-v' in sys.argv or '--verbose' in sys.argv
    only = None
    for a in sys.argv[1:]:
        if a.startswith('--only='):
            only = a.split('=', 1)[1]
    results = {}
    for name, fn in CHECKS:
        if only and only != name:
            continue
        c = C()
        status = 'PASS'
        try:
            r = fn(c)
            if r == 'SKIP':
                status = 'SKIP'
        except Exception as e:
            c.fail.append('EXCEPTION %s: %s' % (type(e).__name__, e))
        if c.fail:
            status = 'FAIL'
        results[name] = (status, c)
        counted = name in COUNTED
        print('[%s] %s%s' % (status, name, '' if counted else '  （额外项，不计入 23 条）'))
        for f in c.fail:
            print('       FAIL: %s' % f)
        if verbose:
            for n in c.info:
                print('       · %s' % n)
    print()
    npass = sum(1 for n in COUNTED if results.get(n, ('MISSING',))[0] == 'PASS')
    nfail = sum(1 for n in COUNTED if results.get(n, ('MISSING',))[0] == 'FAIL')
    nskip = sum(1 for n in COUNTED if results.get(n, ('MISSING',))[0] == 'SKIP')
    missing = [n for n in COUNTED if n not in results]
    print('断言集 %d 条（A 系列 %d + K 系列 %d）：PASS %d / FAIL %d / SKIP %d'
          % (len(COUNTED), len(A_NAMES), len(K_NAMES), npass, nfail, nskip))
    if missing:
        print('未执行：%s' % missing)
    extra = [n for n in results if n not in COUNTED]
    if extra:
        print('额外项：%s' % ' '.join('%s=%s' % (n, results[n][0]) for n in extra))
    # 额外项不进 23 条计数，但其 FAIL 仍须阻塞：口径是「任一 FAIL ⇒ 退出码 1」，SKIP 不阻塞。
    blocking = [n for n in extra if results[n][0] == 'FAIL']
    if blocking:
        print('额外项 FAIL 阻塞退出码：%s' % ' '.join(blocking))
    print('检查对象：%s / %s / %s（依据：%s）' % (N1, N2, N3, NC))
    print('版本：001 %s / 002 %s / 003 %s' % (ver_of(D1.text), ver_of(D2.text), ver_of(D3.text)))
    return 1 if (nfail or missing or blocking) else 0


if __name__ == '__main__':
    sys.exit(main())
