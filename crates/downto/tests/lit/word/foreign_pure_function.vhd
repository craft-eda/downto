-- A pure function has no effect but its result, also with the attribute FOREIGN. One
-- that takes no signal cannot read the activity of any, so the drivers have items
-- (WS-2, LRM 4.2.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: work.p.probe[std.standard.bit return std.standard.integer] has no body in VHDL
-- CHECK-NEXT: sources of s: item 0; unresolved
-- CHECK-NEXT: sources of t: item 1; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the process has no items: work.p.probe[std.standard.bit return std.standard.integer] has no body in VHDL (in work.top(rtl))
-- FILE: t.vhd
package p is
  function probe(x : in bit) return integer;
  attribute foreign of probe : function is "lib probe";
end package;
entity top is
  port (a : in bit);
end entity;
architecture rtl of top is
  signal s, t : bit;
begin
  s <= a;
  t <= a;
  process (a)
    variable v : integer;
  begin
    v := work.p.probe(s);
  end process;
end architecture;
