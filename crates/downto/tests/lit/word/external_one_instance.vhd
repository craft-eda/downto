-- Instances that share a unit share its items. Where an external name drives a
-- signal of one of them, the source has the path of that instance, and the
-- others have no such source. A signal without another source is driven in one
-- and keeps its default value in the other (DS-2, WS-10, LRM 8.7, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: s
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK-NEXT: sources of s: external in :top:b by :top; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:b:s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance a in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => q(0)
-- CHECK-NEXT: instance b in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => q(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign :top:b:s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: sources of q: instance 0 connection 0, instance 1 connection 0; unresolved
-- CHECK-NEXT: sources of :top:b:s: item 0; unresolved
-- FILE: t.vhd
entity leaf is
  port (q : out bit);
end entity;
architecture rtl of leaf is
  signal s : bit;
begin
  q <= s;
end architecture;
entity top is
  port (d : in bit; q : out bit_vector(0 to 1));
end entity;
architecture rtl of top is
begin
  a : entity work.leaf port map (q(0));
  b : entity work.leaf port map (q(1));
  << signal b.s : bit >> <= d;
end architecture;
