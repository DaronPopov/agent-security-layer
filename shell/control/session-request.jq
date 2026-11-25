# The one parser normalizes duplicate object members with jq's last-key rule.
def id_ok: type == "string" and test("\\A[A-Za-z0-9._-]{1,64}\\z");
def reject($id; $reason): {id: $id, error: $reason};
def literal: type == "string" and index("\u0000") == null;
def artifact:
    type == "object" and keys == ["base64"] and
    (.base64 | type == "string" and length > 0 and length % 4 == 0 and
      test("\\A[A-Za-z0-9+/]*={0,2}\\z"));

if length != 1 or (.[0] | type) != "object" then
    reject(null; "invalid_request")
else
    .[0] as $r |
    (if ($r.id | id_ok) then $r.id else null end) as $id |
    if $id == null or $r.schema != 1 or ($r.op | type) != "string" then
        reject($id; "invalid_request")
    elif $r.op == "invoke" then
        if ($r | keys) != ["args","id","op","schema","tool"] or ($r.tool | type) != "string" then
            reject($id; "invalid_request")
        elif (if $r.tool == "artifact inspect" then ($r.args | artifact)
              else ($r.args | type == "array" and all(.[]; literal)) end) then
            $r
        else reject($id; "invalid_arguments") end
    elif $r.op == "capabilities" or $r.op == "reset" or $r.op == "shutdown" then
        if ($r | keys) == ["id","op","schema"] then $r else reject($id; "invalid_request") end
    else reject($id; "unknown_operation") end
end
