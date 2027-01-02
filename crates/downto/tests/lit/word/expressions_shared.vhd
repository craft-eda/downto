-- Equal expressions of a process are one entry, printed once. Those of two
-- processes are not (WS-14, WS-15).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 2 : type 1 = ieee.std_logic_1164."xor"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: expr 8 : type 6 = (ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, c) = '1')
-- CHECK-NEXT: expr 11 : type 4 = type 4'((a & b))
-- CHECK-NEXT: expr 13 : type 4 = type 4'((b & a))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign x : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](expr 2, expr 2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1, 2
-- CHECK-NEXT: item 1: assign y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 8: expr 11(0), else expr 13(0)
-- CHECK-NEXT: item 2: assign z : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 8: expr 11(1), else expr 13(1)
-- CHECK-NEXT: sources of x: item 0; resolved
-- CHECK-NEXT: sources of y: item 1; resolved
-- CHECK-NEXT: sources of z: item 2; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c : in std_logic; x, y, z : out std_logic);
end entity;
architecture rtl of top is
begin
  x <= (a xor b) and (a xor b);
  (y, z) <= std_logic_vector'(a & b) when (a and c) = '1' else std_logic_vector'(b & a);
end architecture;
