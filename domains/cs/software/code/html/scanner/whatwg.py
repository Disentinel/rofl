"""whatwg.py — the WHATWG HTML standard's own source read as a call graph, for @html (domains/cs/software/code/html).

    python3 -I whatwg.py SOURCE > facts/whatwg-surface.rofl

SOURCE is the standard's `source` file (github.com/whatwg/html). A block is an algorithm (`<div algorithm>`) or a
paragraph, list item or definition outside one; what it says is facts in [whatwg], without judgement:

    blk(B, Line, Sec)       block B starts on Line, in the section of the element Sec ("" outside one)
    alg(B)                  B is an algorithm: steps the browser runs, not prose about a concept
    defines(B, T)           B defines the term T (a <dfn>, keyed as the standard links it: data-x, else its text); in an
                            algorithm, a <dfn> of its first paragraph: the algorithm is the term
    names(B, T)             a <dfn> among an algorithm's steps: a concept the steps use, not the steps themselves
    imports(T, Href)        T is a term of another standard, defined at Href (a <dfn data-x-href>): what the
                            browser does below HTML (fetch, the JavaScript engine, the DOM)
    calls(B, T)             B links to the term T (a <span>, or a <dfn> of another spec it imports)
    head_calls(B, T)        B's first paragraph links to T: "The T steps for this type of link are" overrides T
    blk_value(B, E, A, V)   B is in the section about the value V of the attribute A of E (link rel="preload")
    step_of(S, B)           S is a step (<li>, or the <dd> of a case: "Mutate action URL") of the algorithm B; step_calls(S, T), step_attr(S, G, A) what the step
                            itself (not a step under it) links to and names
    step_first(S, T)        T is the first term the step S links to: in "Let V be the result of T ...", what it runs
    step_in(S, P)           S is a step under the step P ("If element has a src attribute: 1. Let maybeURL be ...")
    step_prev(S, P)         P is the step before S in its list; step_otherwise(S) S begins "Otherwise" (it runs
                            where the step before it did not)
    head_var(B, V)          the algorithm B's first paragraph names the variable V: what it is given
    step_var(S, V)          the step S names the variable V; step_let(S, V) the step begins "Let V be" (or "Set V to")
    head_el(B, E)           B's first paragraph names the element E (<code>E</code>): the element whose steps B says
    attr(B, E, A)           B names the content attribute A of E (<code data-x="attr-E-A">)
    element(E)              E has a section of its own ("The E element")
    content_attr(E, G, A)   E has the content attribute A, which the standard keys attr-G-A (an `a` has
                            attr-hyperlink-href, a `video` attr-media-src)
"""
import re
import sys
from html.parser import HTMLParser


def key(s):
    return re.sub(r"\s+", " ", s).strip().lower()


def q(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


class Spec(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out = []
        self.sec = ""
        self.h4 = None
        self.alg = 0          # depth of open <div> inside an algorithm, 0 outside one
        self.divs = []        # for each open <div>: whether it opened an algorithm
        self.blk = None
        self.head_done = False
        self.n = 0
        self.terms = []       # [kind, data-x, text, data-x-href] of each open <span>/<dfn>/<code>, innermost last
        self.elements = set()
        self.in_attrs = False   # inside the dd's of an element's "Content attributes"
        self.kw = None          # (for, keyword) of a section about one value of an attribute: Link type "preload"
        self.kwfor = None
        self.inhead = False
        self.kw = None          # (for, keyword) of a section about one value of an attribute: Link type "preload"
        self.kwfor = None
        self.inhead = False
        self.var = None         # the text of an open <var>
        self.ltext = {}         # each open step's text so far, to see a step that begins "Let"
        self.lis = []           # the steps (<li>) open inside an algorithm, innermost last
        self.lists = []         # for each open <ol>/<ul>: how many steps were open when it began
        self.last_li = {}       # the step before, by depth of list
        self.ddsteps = set()    # steps that are a case's <dd>
        self.psteps = set()     # steps that are a paragraph of one
        self.nli = 0

    def new(self):
        self.n += 1
        self.blk = "b%d" % self.n
        self.head_done = False
        self.out.append("blk[whatwg](%s, %d, %s)." % (q(self.blk), self.getpos()[0], q(self.sec)))
        if self.kw:
            for ea in self.kw[0].split(","):
                el, _, at = ea.strip().partition("/")
                self.out.append("blk_value[whatwg](%s, %s, %s, %s)." % (q(self.blk), q(el), q(at), q(self.kw[1])))

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "h4":
            self.h4 = ""
        if tag in ("h2", "h3", "h4"):
            self.sec = ""
        if tag in ("h2", "h3", "h4", "h5"):
            self.kw = None
            self.inhead = True
        if tag == "dfn" and self.inhead and "attr-value" in a and a.get("for"):
            self.kwfor = a["for"]
        if tag == "div":
            opens = "algorithm" in a and self.alg == 0
            self.divs.append(opens)
            if opens:
                self.alg = 1
                self.new()
                self.out.append("alg[whatwg](%s)." % q(self.blk))
            elif self.alg:
                self.alg += 1
        if not self.alg and tag in ("p", "li", "dd", "dt", "td"):
            self.new()
        if tag in ("ol", "ul", "dl"):
            self.lists.append(len(self.lis))
            self.last_li[len(self.lists)] = None
        if self.alg and tag == "p" and self.lis and self.lis[-1] in self.ddsteps:
            # each paragraph of a case's <dd> is a step of its own
            self.nli += 1
            st = "s%d" % self.nli
            self.out.append("step_of[whatwg](%s, %s)." % (q(st), q(self.blk)))
            self.out.append("step_in[whatwg](%s, %s)." % (q(st), q(self.lis[-1])))
            self.lis.append(st)
            self.psteps.add(st)
        if self.alg and tag in ("li", "dd"):
            del self.lis[self.lists[-1] if self.lists else 0:]   # a <li> ends the one before it
            prev = self.last_li.get(len(self.lists))
            self.nli += 1
            if prev:
                self.out.append("step_prev[whatwg](%s, %s)." % (q("s%d" % self.nli), q(prev)))
            if self.lis:
                self.out.append("step_in[whatwg](%s, %s)." % (q("s%d" % self.nli), q(self.lis[-1])))
            self.last_li[len(self.lists)] = "s%d" % self.nli
            if tag == "dd":
                self.ddsteps.add("s%d" % self.nli)
            self.lis.append("s%d" % self.nli)
            self.out.append("step_of[whatwg](%s, %s)." % (q(self.lis[-1]), q(self.blk)))
        if tag == "dt":
            self.in_attrs = False
        if tag == "span" and a.get("data-x") == "concept-element-attributes":
            self.in_attrs = True
        if tag == "var" and (self.lis or (self.alg and not self.head_done)):
            self.var = ""
        if tag in ("span", "dfn", "code") and (self.blk or self.inhead):
            self.terms.append([tag, a.get("data-x"), "", a.get("data-x-href")])

    def handle_endtag(self, tag):
        if tag in ("h2", "h3", "h4", "h5"):
            self.inhead = False
        if tag == "h4" and self.h4 is not None:
            m = re.match(r"\s*The\s+(\S+)\s+element\s*$", self.h4)
            if m:
                self.sec = m.group(1)
                self.elements.add(self.sec)
            self.h4 = None
        if tag == "div" and self.divs:
            if self.divs.pop():
                self.alg = 0
                self.blk = None
                self.lis, self.lists = [], []
            elif self.alg:
                self.alg -= 1
        if tag == "p" and self.alg:
            self.head_done = True
            if self.lis and self.lis[-1] in self.psteps:
                self.lis.pop()
        if tag in ("li", "dd") and self.lis and len(self.lis) > (self.lists[-1] if self.lists else 0):
            self.lis.pop()
        if tag in ("ol", "ul", "dl") and self.lists:
            del self.lis[self.lists.pop():]
        if tag == "var" and self.var is not None and not self.lis:
            self.out.append("head_var[whatwg](%s, %s)." % (q(self.blk), q(key(self.var))))
            self.var = None
        if tag == "var" and self.var is not None and self.lis:
            v, s = key(self.var), self.lis[-1]
            self.var = None
            self.out.append("step_var[whatwg](%s, %s)." % (q(s), q(v)))
            if s not in self.ltext.get("_let", set()) and re.match(r"\s*(let|set)\b", self.ltext.get(s, ""), re.I):
                self.ltext.setdefault("_let", set()).add(s)
                self.out.append("step_let[whatwg](%s, %s)." % (q(s), q(v)))
        if self.terms and tag == self.terms[-1][0]:
            kind, dx, text, href = self.terms.pop()
            if kind == "code" and self.kwfor and self.inhead:
                self.kw = (self.kwfor, text.strip())
                self.kwfor = None
            if not self.blk:
                return
            b = q(self.blk)
            if kind == "dfn" and href:
                self.out.append("imports[whatwg](%s, %s)." % (q(key(dx or text)), q(href)))
            elif kind == "dfn":
                rel = "defines" if not (self.alg and self.head_done) else "names"
                self.out.append("%s[whatwg](%s, %s)." % (rel, b, q(key(dx or text))))
            elif kind == "span":
                self.out.append("calls[whatwg](%s, %s)." % (b, q(key(dx or text))))
                if self.alg and not self.head_done:
                    self.out.append("head_calls[whatwg](%s, %s)." % (b, q(key(dx or text))))
                if self.lis:
                    st = self.lis[-1]
                    self.out.append("step_calls[whatwg](%s, %s)." % (q(st), q(key(dx or text))))
                    firsts = self.ltext.setdefault("_first", set())
                    if st not in firsts:
                        firsts.add(st)
                        self.out.append("step_first[whatwg](%s, %s)." % (q(st), q(key(dx or text))))
            elif kind == "code":
                if dx and dx.startswith("attr-"):
                    parts = dx.split("-", 2)
                    if len(parts) == 3:
                        self.out.append("attr[whatwg](%s, %s, %s)." % (b, q(parts[1]), q(parts[2])))
                        if self.lis:
                            self.out.append("step_attr[whatwg](%s, %s, %s)." % (q(self.lis[-1]), q(parts[1]), q(parts[2])))
                        if self.in_attrs and self.sec:
                            self.out.append("content_attr[whatwg](%s, %s, %s)." % (q(self.sec), q(parts[1]), q(parts[2])))
                elif not dx and not self.head_done and re.fullmatch(r"[a-z][a-z0-9]*", text.strip()):
                    self.out.append("head_el[whatwg](%s, %s)." % (b, q(text.strip())))

    def handle_data(self, data):
        if self.var is not None:
            self.var += data
        if self.lis:
            s = self.lis[-1]
            self.ltext[s] = self.ltext.get(s, "") + data
            seen = self.ltext.setdefault("_oth", set())
            if s not in seen and len(self.ltext[s].strip()) >= 9:
                seen.add(s)
                if re.match(r"\s*otherwise\b", self.ltext[s], re.I):
                    self.out.append("step_otherwise[whatwg](%s)." % q(s))
        if self.h4 is not None:
            self.h4 += data
        for t in self.terms:
            t[2] += data


def main():
    src = open(sys.argv[1], encoding="utf-8").read()
    p = Spec()
    p.feed(src)
    print("-- whatwg-surface.rofl — written by scanner/whatwg.py from the WHATWG HTML standard's source; do not edit")
    for e in sorted(p.elements):
        print("element[whatwg](%s)." % q(e))
    seen = set()
    for line in p.out:
        if line not in seen:
            seen.add(line)
            print(line)


main()
