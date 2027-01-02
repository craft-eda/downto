-- Records, arrays of arrays and signals of packages are assigned as a whole or
-- in part (WS-3, WS-6).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign x.f : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."xor"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a.h(0), b(1).f)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign x.h : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a.h
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign y(0) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (.0 => '0', .1 => (others => a.f))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign y(1).h(1) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 0
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign work.p.shared_out : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b(0).h(1)
-- CHECK-NEXT: sources of x: item 0, item 1; fields (resolved, elements resolved)
-- CHECK-NEXT: sources of y: item 2, item 3; elements fields (resolved, elements resolved)
-- CHECK-NEXT: sources of work.p.shared_out: item 4; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  type pair is record f : std_logic; h : std_logic_vector(1 downto 0); end record;
  type pairs is array (natural range <>) of pair;
  signal shared_in, shared_out : std_logic;
end package;
library ieee;
use ieee.std_logic_1164.all;
use work.p.all;
entity top is
  port (a : in pair; b : in pairs(0 to 1); x : out pair; y : out pairs(1 downto 0));
end entity;
architecture rtl of top is
begin
  x.f <= a.h(0) xor b(1).f;
  x.h <= a.h;
  y(0) <= (f => '0', h => (others => a.f));
  y(1).h(1) <= shared_in;
  shared_out <= b(0).h(1);
end architecture;
