-- A port of a block has its mode where an external name denotes it too: one of mode
-- `in` has no driver that an item could be, and one of mode `out` has one (WS-11,
-- WS-12, LRM 6.5.2, 8.7, 11.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 1 b in 0: block at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port p : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => i
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: sources of p: external in :top:u by :top; unresolved
-- CHECK-NEXT: sources of o: external in :top:u by :top; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:b:p : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:u:b:o : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: :top:u:b:p has no driver that can be assigned
-- CHECK-NEXT: without item: :top:u:b:p
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign :top:u:b:o : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: sources of :top:u:b:p: process 0; unresolved
-- CHECK-NEXT: sources of :top:u:b:o: item 0; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of :top:u:b:p has no item: :top:u:b:p has no driver that can be assigned (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
  port (i : in bit);
end entity;
architecture rtl of leaf is
begin
  b : block
    port (p : in bit; o : out bit);
    port map (p => i, o => open);
  begin
  end block;
end architecture;
entity top is
  port (d : in bit);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf port map (d);
  << signal u.b.p : bit >> <= d;
  << signal u.b.o : bit >> <= d;
end architecture;
