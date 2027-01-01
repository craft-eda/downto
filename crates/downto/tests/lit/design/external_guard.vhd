-- An external name of the implicit signal GUARD of a block is unknown (DS-12, LRM
-- 8.7, 11.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 1 b in 0: block guarded by (i = '1') : type 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal guard : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: a name of the sensitivity list: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a name of the sensitivity list is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: process in block 0: assignment on unknown 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: q <= unknown 1
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: a name of the sensitivity list is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name whose object is not known (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
  port (i : in bit);
end entity;
architecture rtl of leaf is
begin
  b : block (i = '1')
  begin
  end block;
end architecture;
entity top is
  port (d : in bit; q : out boolean);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf port map (d);
  q <= << signal u.b.guard : boolean >>;
end architecture;
