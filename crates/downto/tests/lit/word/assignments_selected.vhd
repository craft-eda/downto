-- A selected assignment is one item with a `case` that has the choices of the
-- source. The matching one compares by the matching relation, and is kept also
-- where its selector is static (WS-4, WS-6, LRM 10.5.4, 10.9).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign x : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case s, "00" (0 to 1): a, "01" (0 to 1) | "1X" (0 to 1): b, others: '-'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case? s, "1-" (0 to 1): a, "01" (0 to 1): b, others: '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign z : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case n, 0 to 2 | 7: a, 6 downto 3: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign p : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign q : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case? g, "1-" (0 to 1): a, others: b
-- CHECK-NEXT: sources of x: item 0; resolved
-- CHECK-NEXT: sources of y: item 1; resolved
-- CHECK-NEXT: sources of z: item 2; resolved
-- CHECK-NEXT: sources of p: item 3; resolved
-- CHECK-NEXT: sources of q: item 4; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (g : std_logic_vector(1 downto 0) := "10");
  port (a, b : in std_logic; s : in std_logic_vector(1 downto 0);
        n : in integer range 0 to 7; x, y, z, p, q : out std_logic);
end entity;
architecture rtl of top is
begin
  with s select x <= a when "00", b when "01" | "1X", '-' when others;
  with s select? y <= a when "1-", b when "01", '0' when others;
  with n select z <= a when 0 to 2 | 7, b when 6 downto 3;
  with g select p <= a when "00", b when "10", '0' when others;
  with g select? q <= a when "1-", b when others;
end architecture;
