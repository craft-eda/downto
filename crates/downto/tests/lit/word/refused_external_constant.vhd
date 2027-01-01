-- The standard names no external name among the primaries of a static
-- expression, and the tool takes an external constant as static where the
-- language requires that. An actual with one can thus be a value or make an
-- anonymous signal, and the instance is refused (WS-11, WS-12, LRM 6.5.6.3,
-- 8.7, 9.4.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.store(rtl)
-- CHECK: constant c : type 0 = '1' at t.vhd:{{[0-9.]+}}
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign o : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (not i)
-- CHECK-NEXT: sources of o: item 0; unresolved
-- CHECK: unit 2: work.top(rtl)
-- CHECK: port q : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance m in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u0 in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => '1'
-- CHECK-NEXT: port 1 => q(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: sources of q: item 0, instance 1 connection 1; unresolved
-- CHECK-NEXT: instance 1: refused (unknown) at t.vhd:{{[0-9.]+}}: it is not known whether the actual is static or a signal, so not either whether an anonymous signal has its value (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: instance u0 is refused: it is not known whether the actual is static or a signal, so not either whether an anonymous signal has its value (LRM 6.5.6.3) (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
  port (i : in bit; o : out bit);
end entity;
architecture rtl of leaf is
begin
  o <= not i;
end architecture;
entity store is
end entity;
architecture rtl of store is
  constant c : bit := '1';
begin
end architecture;
entity top is
  port (q : out bit_vector(0 to 1));
end entity;
architecture rtl of top is
begin
  m : entity work.store;
  u0 : entity work.leaf port map (i => << constant .top.m.c : bit >>, o => q(0));
  q(1) <= << constant .top.m.c : bit >>;
end architecture;
