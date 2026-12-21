-- Group templates and groups (LRM 6.9, 6.10): a box entry takes zero or
-- more constituents. GHDL 6.1.0 rejects m1, whose box entry has none;
-- NVC 1.23.1 crashes on the attribute specification of a group.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 159..162 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 306..314 "paired" : std.standard.string
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  group pair is (signal, signal);
  group many is (constant, signal <>);
  signal s, t, u : bit;
  constant k : bit := '0';
  group p1 : pair (s, t);
  group m1 : many (k);
  group m2 : many (k, s, t, u);
  attribute note : string;
  attribute note of p1 : group is "paired";
begin
end;
