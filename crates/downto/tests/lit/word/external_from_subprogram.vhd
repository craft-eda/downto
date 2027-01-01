-- A procedure can drive a signal by an external name, which is then a driver of
-- the process that calls it, and a function can read one. (WS-10, WS-11, LRM
-- 8.7, 10.5.2.1, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: signal x : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal y : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of x: external in :top:u by :top; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:y : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:u:x : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: item 0: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 0
-- CHECK-NEXT: item 1: assign :top:u:x : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK-NEXT: sources of :top:u:x: item 1; unresolved
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
  signal x, y : bit;
begin
end architecture;
entity top is
  port (d : in bit; q : out bit);
end entity;
architecture rtl of top is
  impure function seen return bit is
  begin
    return << signal .top.u.y : bit >>;
  end function;
begin
  u : entity work.leaf;
  process (all)
    procedure drive (v : in bit) is
    begin
      << signal .top.u.x : bit >> <= v;
    end procedure;
  begin
    drive(d);
    q <= seen;
  end process;
end architecture;
