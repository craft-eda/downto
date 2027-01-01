-- The rule for the signals that a concurrent assignment waits for takes the
-- names in the assignment, and not those that the body of a function it calls
-- reads. The process of such an assignment keeps an old value where an item
-- would not, and is refused (WS-5, LRM 10.2, 11.6).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK: downto-design 6
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK: item 0: assign x : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK: data: v(i)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for b, i
-- CHECK: without item: y
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for i
-- CHECK: without item: z
-- CHECK: sources of x: item 0; resolved
-- CHECK: sources of y: process 1; resolved
-- CHECK: sources of z: process 2; resolved
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of y has no item: the process does not wait for b, i (in work.top(rtl))
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of z has no item: the process does not wait for i (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in std_logic; i, j : in integer range 0 to 1; x, y, z : out std_logic);
end entity;
architecture rtl of top is
  type pair is record f : std_logic; h : std_logic_vector(0 to 1); end record;
  type pairs is array (0 to 1) of pair;
  signal b : pairs;
  signal v : std_logic_vector(0 to 1);
  impure function read return std_logic is begin return b(i).f; end function;
begin
  x <= v(i);
  y <= a xor read;
  z <= read and b(j).f;
end architecture;
