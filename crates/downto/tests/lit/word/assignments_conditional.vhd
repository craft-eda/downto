-- A conditional assignment that ends in `else` is one item with a `select`,
-- whose conditions are in the order of the source. A condition with a value
-- known when the design is elaborated decides at once (WS-4, WS-6, LRM 9.2.9,
-- 10.5.3, 10.8).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign x : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = '1'): a, (c = '0'): b, else 'X'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select ieee.std_logic_1164."??"[ieee.std_logic_1164.std_ulogic return std.standard.boolean](c): a, ((n > 3) and (n /= 5)): ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](b), else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign z : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign w : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = 'H'): b, (n = 1): c, else a
-- CHECK-NEXT: sources of x: item 0; resolved
-- CHECK-NEXT: sources of y: item 1; resolved
-- CHECK-NEXT: sources of z: item 2; resolved
-- CHECK-NEXT: sources of w: item 3; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (fast : boolean := false);
  port (a, b, c : in std_logic; n : in integer range 0 to 7; x, y, z, w : out std_logic);
end entity;
architecture rtl of top is
begin
  x <= a when c = '1' else b when c = '0' else 'X';
  y <= a when c else not b when n > 3 and n /= 5 else '0';
  z <= a when fast else b when not fast else c;
  w <= a when fast else b when c = 'H' else c when n = 1 else a when true else b;
end architecture;
