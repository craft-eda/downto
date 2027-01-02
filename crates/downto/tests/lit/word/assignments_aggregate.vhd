-- An aggregate as target gives an item for each signal it names, with its part
-- of the value, in the order of the objects. An element that is named twice is
-- an error (WS-6, LRM 9.3.3.3, 10.5.2.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 2 : type 6 = (w & a)
-- CHECK-NEXT: expr 9 : type 10 = (a = '1')
-- CHECK-NEXT: expr 12 : type 8 = v(3 downto 2) as type 8
-- CHECK-NEXT: expr 23 : type 12 = v(2 downto 0) as type 12
-- CHECK-NEXT: expr 29 : type 13 = v as type 13
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: item 0: assign d : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2(0)
-- CHECK-NEXT: item 1: assign s : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2(1 to 4) as type 3
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2, 3
-- CHECK-NEXT: item 2: assign c : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 9: '0', else expr 12(0)
-- CHECK-NEXT: item 3: assign e : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 9: '1', else expr 12(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4, 5
-- CHECK-NEXT: item 4: assign r.f : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 23(2)
-- CHECK-NEXT: item 5: assign r.h : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 23(0 to 1) as type 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6, 7, 8
-- CHECK-NEXT: item 6: assign t(3) : type 2, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 29(2)
-- CHECK-NEXT: item 7: assign t(2) : type 2, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 29(3)
-- CHECK-NEXT: item 8: assign t(1 downto 0) : type 4, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 29(0 to 1) as type 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the target names an element of s twice, which is an error (LRM 10.5.2.1)
-- CHECK-NEXT: without item: s(3 downto 1), s(2)
-- CHECK-NEXT: sources of c: item 2; resolved
-- CHECK-NEXT: sources of d: item 0; resolved
-- CHECK-NEXT: sources of e: item 3; resolved
-- CHECK-NEXT: sources of s: item 1, process 4; elements resolved
-- CHECK-NEXT: sources of t: item 6, item 7, item 8; elements resolved
-- CHECK-NEXT: sources of r: item 4, item 5; fields (resolved, elements resolved)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the drivers of s(3 downto 1) and other signals have no items: the target names an element of s twice, which is an error (LRM 10.5.2.1) (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in std_logic; v, w : in std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  type pair is record f : std_logic; h : std_logic_vector(1 downto 0); end record;
  signal c, d, e : std_logic;
  signal s, t : std_logic_vector(3 downto 0);
  signal r : pair;
begin
  (d, s) <= w & a;
  (1 => e, 0 => c) <= std_logic_vector'("01") when a = '1' else v(3 downto 2);
  (r.h, r.f) <= v(2 downto 0);
  (t(1 downto 0), t(3), t(2)) <= v after 1 ns;
  (s(3 downto 1), s(2)) <= v;
end architecture;
