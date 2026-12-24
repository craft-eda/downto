-- In JSON an unknown stands where the value or range would, as the index of
-- its entry, which has the reason and the diagnostic (DS-12). Numbers of
-- type REAL are strings.
-- RUN: downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: "indexes":[{"type":{{[0-9]+}},"range":{"unknown":0}}]
-- CHECK-SAME: "unknowns":[{"reason":"unconstrained","code":"DT0600","message":"port d leaves an index range open that no actual gives (LRM 5.3.2.2, 14.2) (in work.top(rtl))","span":[0,65,66]}]
-- CHECK-SAME: "value":{"real":"0.1"}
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
