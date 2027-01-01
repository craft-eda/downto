-- The subtype indication of an external name gives an element of a record other
-- index ranges, and the elements match from left to right. So `b(3)` of the name
-- is `b(0)` of the object. Without a constraint the ranges are those of the
-- object (WS-5, WS-11, LRM 8.7, 9.2.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: signal s : type 3, unresolved = (a => '0', b => "0001" (3 downto 0)) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of s: external in :top:u by :top; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port c : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port y : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:s : type 5, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register :top:u:s.b(0) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' to '1': d
-- CHECK-NEXT: initial: 1, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign x : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 0 as type 7.b(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 0.b(0)
-- CHECK-NEXT: sources of x: item 1; unresolved
-- CHECK-NEXT: sources of y: item 2; unresolved
-- CHECK-NEXT: sources of :top:u:s: item 0; unresolved
-- FILE: t.vhd
package p is
  type r is record
    a : bit;
    b : bit_vector;
  end record;
end package;
use work.p.all;
entity leaf is
end entity;
architecture rtl of leaf is
  signal s : r(b(3 downto 0)) := ('0', "0001");
begin
end architecture;
use work.p.all;
entity top is
  port (d, c : in bit; x, y : out bit);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  process (c)
  begin
    if c = '1' and c'event then
      << signal u.s : r(b(0 to 3)) >>.b(3) <= d;
    end if;
  end process;
  x <= << signal u.s : r(b(0 to 3)) >>.b(0);
  y <= << signal u.s : r >>.b(0);
end architecture;
