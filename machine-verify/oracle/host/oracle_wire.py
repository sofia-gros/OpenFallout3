"""Oracle correspondence table for the oracle experiment.

Loads oracle_table.json (hand-built ground truth for the sample rows)
and answers:
  method_answer(owner, name)  -> dict(unit, owner, name, free) | None
  struct_layout(name)         -> decl-format layout dict | None
  struct_candidates(name)     -> [layout dict, ...] | None

Keyed by the row VA from env ORACLE_ROW_VA.  Every lookup is logged
via oracle_log when ORACLE_LOG is set.  Nothing here runs unless the
caller checks enabled() (env ORACLE=1).
"""
import json
import os

_HERE = os.path.dirname(os.path.abspath(__file__))
_TABLE_PATH = os.path.join(_HERE, "..", "oracle_table.json")
_table = None


def enabled():
    return os.environ.get("ORACLE") == "1"


def _load():
    global _table
    if _table is None:
        try:
            with open(_TABLE_PATH, encoding="utf-8") as fh:
                _table = json.load(fh)
        except Exception:
            _table = {"methods": {}, "structs": {}}
    return _table


def _row():
    return os.environ.get("ORACLE_ROW_VA") or ""


def _log(kind, key, hit):
    try:
        import oracle_log
        oracle_log.log(kind, key=key, hit=hit, row=_row())
    except Exception:
        pass


def method_answer(owner, name):
    tab = _load()
    key = "%s|%s|%s" % (_row(), owner, name)
    ent = (tab.get("methods") or {}).get(key)
    hit = bool(ent and ent.get("status") == "answer")
    _log("oracle-method-query", key, hit)
    if not hit:
        return None
    return ent


def _convert_layout(lay):
    """oracle_table layout JSON -> decl tuple format (types only)."""
    import typedb_wire
    out = dict(lay)
    out["fields"] = {fn: typedb_wire._tupleize(ty)
                     for fn, ty in (lay.get("fields") or {}).items()}
    return out


def struct_layout(name):
    tab = _load()
    key = "%s|%s" % (_row(), name)
    ent = (tab.get("structs") or {}).get(key)
    hit = bool(ent and ent.get("status") == "answer"
               and ent.get("layout"))
    _log("oracle-struct-query", key, hit)
    if not hit:
        return None
    return _convert_layout(ent["layout"])


def struct_candidates(name):
    tab = _load()
    key = "%s|%s" % (_row(), name)
    ent = (tab.get("structs") or {}).get(key)
    if not ent or ent.get("status") != "candidates":
        return None
    return [_convert_layout(c["layout"]) for c in ent["candidates"]]


def all_struct_layouts():
    """{name: decl-format layout} for every answered struct of the
    current row (used to overlay parsed infos whose own parse of the
    name resolved to a wrong or field-less namesake)."""
    tab = _load()
    out = {}
    prefix = _row() + "|"
    for key, ent in (tab.get("structs") or {}).items():
        if key.startswith(prefix) and ent.get("status") == "answer" \
                and ent.get("layout"):
            out[key[len(prefix):]] = _convert_layout(ent["layout"])
    return out
