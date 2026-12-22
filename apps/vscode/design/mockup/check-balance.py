import glob
import sys
from html.parser import HTMLParser

VOID = {'meta', 'br', 'img', 'input', 'hr', 'link'}


class Checker(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.stack = []
        self.errors = []

    def handle_starttag(self, tag, attrs):
        if tag not in VOID:
            self.stack.append((tag, self.getpos()))

    def handle_endtag(self, tag):
        names = [t for t, _ in self.stack]
        if tag not in names:
            self.errors.append(('stray close', tag, self.getpos()))
            return
        while self.stack[-1][0] != tag:
            self.errors.append(('unclosed', self.stack.pop()))
        self.stack.pop()


for path in sorted(glob.glob(sys.argv[1] + '/project/*.dc.html')):
    checker = Checker()
    checker.feed(open(path).read())
    left = [t for t, _ in checker.stack]
    print(path.split('/')[-1].ljust(30), 'errors:', checker.errors[:4], 'left open:', left[:4])
