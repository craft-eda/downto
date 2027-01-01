-- The subtype indication of an external name of an array gives the index ranges
-- it is seen with, so a part is the element of the object at the same position.
-- One that gives no range, or the same, is the object as it is (WS-11, LRM 8.7,
-- 9.2.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: signal v : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal w : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of v: external in :top:u by :top; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:v : type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:u:w : type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign :top:u:v(3) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1, 2, 3, 4
-- CHECK-NEXT: item 1: assign q(0) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 1 as type 5(1)
-- CHECK-NEXT: item 2: assign q(1) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 1(3)
-- CHECK-NEXT: item 3: assign q(2) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 1(0)
-- CHECK-NEXT: item 4: assign o : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 1
-- CHECK-NEXT: sources of q: item 1, item 2, item 3; unresolved
-- CHECK-NEXT: sources of o: item 4; unresolved
-- CHECK-NEXT: sources of :top:u:v: item 0; unresolved
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
  signal v, w : bit_vector(3 downto 0);
begin
end architecture;
entity top is
  port (d : in bit; q : out bit_vector(0 to 2); o : out bit_vector(3 downto 0));
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  process (d)
    alias up is << signal .top.u.v : bit_vector(0 to 3) >>;
  begin
    up(0) <= d;
  end process;
  process (<< signal .top.u.w : bit_vector(1 to 4) >>)
    alias up is << signal .top.u.w : bit_vector(1 to 4) >>;
    alias any is << signal .top.u.w : bit_vector >>;
  begin
    q(0) <= up(1);
    q(1) <= any(3);
    q(2) <= << signal .top.u.w : bit_vector(3 downto 0) >>(0);
    o <= any;
  end process;
end architecture;
