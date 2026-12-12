# Text helpers in the manner of Django's django/utils/text.py and Python's own docs: memory only.
import re
import json
import hashlib
import base64
import textwrap
from collections import OrderedDict, Counter
from urllib.parse import urlencode, urlparse


def slugify(value):
    value = re.sub(r"[^\w\s-]", "", str(value).lower())
    return re.sub(r"[-\s]+", "-", value).strip("-_")


def word_counts(text):
    return Counter(text.split()).most_common(10)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def encode_token(payload):
    raw = json.dumps(payload, sort_keys=True).encode("utf-8")
    return base64.urlsafe_b64encode(raw).decode("ascii")


def build_url(base, params):
    parts = urlparse(base)
    return parts._replace(query=urlencode(params)).geturl()


def wrap(text):
    return textwrap.fill(text, width=72)


def ordered(pairs):
    d = OrderedDict(pairs)
    d.move_to_end(next(iter(d)))
    return list(d.keys())


def pattern_names(src):
    pat = re.compile(r"(?P<name>\w+)=")
    return [m.group("name") for m in pat.finditer(src)]
