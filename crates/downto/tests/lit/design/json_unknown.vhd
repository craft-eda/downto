-- In JSON an unknown stands where the value or range would, as the index of
-- its entry, which has the diagnostic that explains it (DS-12). Numbers of
-- type REAL are strings.
-- RUN: downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: "kind":{"floating":{"range":{"static":["-1.7976931348623157e308","to","1.7976931348623157e308"]}}}
-- CHECK-SAME: "indexes":[{"type":{{[0-9]+}},"range":{"unknown":0}}]
-- CHECK-SAME: "unknowns":[{"what":"an index range of port d","span":[1,65,66],"explanation":{"reason":"unconstrained","code":"DT0600","message":"an index range of port d is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))","span":[1,65,66]}}]
-- CHECK-SAME: "init":{"value":{"real":"0.1"}}
-- FILE: t.vhd
entity top is
  generic (
    scale : real := 0.1);
  port (
    d : in bit_vector);
end entity;
architecture rtl of top is
begin
end architecture;
